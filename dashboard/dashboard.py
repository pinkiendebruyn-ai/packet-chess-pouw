import json
import os
import random

import pandas as pd
import plotly.graph_objects as go
import streamlit as st

ROOT = Path(__file__).resolve().parent.parent if False else None
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
BENCH = ROOT / "benchmarks"
DOCS = ROOT / "docs"
LOG_PATH = ROOT / "telemetry_log.json"


PRESETS = {
    "AES-8 (Rijndael S-Box — 32-AND Boyar-Peralta Record)": {
        "json": BENCH / "aes_150ep.json",
        "report": DOCS / "BENCHMARK_REPORT.md",
        "target": 32,
    },
    "ZKP-CUBE-8 (GF(2^8) x^3 SNARK/STARK Map)": {
        "json": BENCH / "zkp_cube_100ep.json",
        "report": DOCS / "ZKP_CUBE_REPORT.md",
        "target": 28,
    },
    "KECCAK-CHI-5 (Post-Quantum SHA-3 Row Layer)": {
        "json": BENCH / "keccak_50ep.json",
        "report": DOCS / "KECCAK_REPORT.md",
        "target": 5,
    },
}

TARGETS = {
    "PRESENT-4": 4, "ASCON-5": 5, "KECCAK-CHI-5": 5,
    "ZKP-CUBE-8": 28, "AES-8": 32,
}


def mock_data():
    random.seed(42)
    history = []
    best = 20
    for e in range(50):
        best = max(4, best - random.randint(0, 1))
        history.append({
            "epoch": e,
            "best_and_count": best,
            "best_and_depth": 3,
            "gene_library_size": 1 + e // 3,
            "t_stat": round(random.uniform(0.5, 4.0), 3),
            "accepted": e + 1,
            "rejected": e,
        })
    lib = []
    for i in range(17):
        lib.append({
            "id": f"G{i:08x}",
            "discoverer_id": f"honest_{i}",
            "and_cost": random.randint(4, 12),
            "reuse_count": random.randint(0, 5),
        })
    best_circuit = {
        "n_inputs": 4,
        "n_outputs": 4,
        "n_regs": 32,
        "instrs": [
            {"op": "Xor", "dst": 4, "a": 0, "b": 1, "c": 0},
            {"op": "And", "dst": 5, "a": 2, "b": 3, "c": 0},
        ],
        "outputs": [4, 5, 6, 7],
    }
    return {
        "sbox": "mock",
        "epochs": 50,
        "history": history,
        "gene_library": lib,
        "best_and_count": best,
        "best_circuit": best_circuit,
    }


def load_data(choice, uploaded):
    demo_active = False
    data = None
    if uploaded is not None:
        try:
            data = json.load(uploaded)
        except Exception:
            st.sidebar.error("Invalid JSON file")
    elif choice == "Upload Custom telemetry_log.json":
        if LOG_PATH.exists():
            with open(LOG_PATH) as f:
                data = json.load(f)
        else:
            data = mock_data()
            demo_active = True
    else:
        preset = PRESETS.get(choice)
        if preset and preset["json"].exists():
            with open(preset["json"]) as f:
                data = json.load(f)
        else:
            data = mock_data()
            demo_active = True
    if data is None:
        data = mock_data()
        demo_active = True
    return data, demo_active


def main():
    st.set_page_config(page_title="Packet Chess PoUW", layout="wide")
    st.title("Public Ledger Health Checker")

    choice = st.sidebar.selectbox("Benchmark", list(PRESETS.keys()) + ["Upload Custom telemetry_log.json"])
    uploaded = None
    if choice == "Upload Custom telemetry_log.json":
        uploaded = st.sidebar.file_uploader("Upload custom telemetry_log.json", type=["json"])

    auto = st.sidebar.checkbox("Auto-refresh", value=False)
    if auto and hasattr(st, "rerun"):
        st.rerun()

    data, demo_active = load_data(choice, uploaded)
    if demo_active:
        st.info("Simulated demo data is active (selected file missing).")

    st.caption(f"Target S-Box: {str(data.get('sbox', 'unknown')).upper()}")

    hist = pd.DataFrame(data["history"])
    lib = pd.DataFrame(data["gene_library"])

    # KPI row
    c1, c2, c3, c4 = st.columns(4)
    c1.metric("Epochs", data.get("epochs", len(hist)))
    c2.metric("Best AND count", data.get("best_and_count"))
    if not hist.empty and "best_and_depth" in hist.columns:
        c2.metric("Best AND depth", int(hist["best_and_depth"].iloc[-1]))
    c3.metric("gene_library size", len(lib))
    c4.metric("Total rejected", int(hist["rejected"].iloc[-1]) if not hist.empty else 0)

    # Comparison banner
    target = PRESETS.get(choice, {}).get("target") if choice in PRESETS else None
    if target is not None:
        st.info(f"Achieved {data.get('best_and_count')} ANDs vs academic target {target}.")

    # AND reduction curve
    if not hist.empty:
        fig1 = go.Figure()
        fig1.add_trace(go.Scatter(x=hist["epoch"], y=hist["best_and_count"], name="Best AND count"))
        fig1.update_layout(title="ZKP Multiplicative Complexity Reduction", xaxis_title="Epoch", yaxis_title="AND gates")
        st.plotly_chart(fig1, use_container_width=True)

    # gene_library growth & royalty
    if not lib.empty:
        fig2 = go.Figure()
        fig2.add_trace(go.Bar(x=lib["id"], y=lib["and_cost"], name="AND cost"))
        fig2.add_trace(go.Bar(x=lib["id"], y=lib["reuse_count"], name="Reuse count"))
        fig2.update_layout(title="gene_library Growth & Royalties", barmode="group")
        st.plotly_chart(fig2, use_container_width=True)

    # Welch t scatter
    if not hist.empty:
        fig3 = go.Figure()
        fig3.add_trace(go.Scatter(x=hist["epoch"], y=hist["t_stat"], mode="markers", name="|t|"))
        fig3.add_hline(y=4.5, line_dash="dash", line_color="red", annotation_text="threshold 4.5")
        fig3.add_hline(y=-4.5, line_dash="dash", line_color="red")
        fig3.update_layout(title="Welch |t|-statistic", xaxis_title="Epoch", yaxis_title="t")
        st.plotly_chart(fig3, use_container_width=True)

    # Synchronized report
    report_path = None
    if choice in PRESETS:
        report_path = PRESETS[choice]["report"]
    with st.expander("Full Cryptographic Audit Report"):
        if report_path and Path(report_path).exists():
            with open(report_path) as f:
                st.markdown(f.read())
        else:
            st.write("No report available.")

    # Circuit DNA inspector
    st.subheader("Circuit DNA Assembly Inspector")
    bc = data.get("best_circuit")
    if bc:
        st.json(bc)
    else:
        st.write("No circuit data")


if __name__ == "__main__":
    main()
