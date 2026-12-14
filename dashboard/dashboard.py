import argparse
import json
import os
import random
import sys

import pandas as pd
import plotly.graph_objects as go
import streamlit as st

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
LOG_PATH = os.path.join(ROOT, "telemetry_log.json")


def load_data(demo=False):
    if demo or not os.path.exists(LOG_PATH):
        return mock_data()
    with open(LOG_PATH) as f:
        return json.load(f)


def mock_data():
    random.seed(42)
    history = []
    best = 20
    for e in range(50):
        best = max(4, best - random.randint(0, 1))
        history.append({
            "epoch": e,
            "best_and_count": best,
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
        "epochs": 50,
        "history": history,
        "gene_library": lib,
        "best_and_count": best,
        "best_circuit": best_circuit,
    }


def find_log_path():
    for cand in ["telemetry_log.json", os.path.join("..", "telemetry_log.json")]:
        if os.path.exists(cand):
            return cand
    return None


def main():
    st.set_page_config(page_title="Packet Chess PoUW", layout="wide")
    st.title("Public Ledger Health Checker")


    auto = st.sidebar.checkbox("Auto-refresh", value=False)
    if auto and hasattr(st, "rerun"):
        st.rerun()

    uploaded = st.sidebar.file_uploader("Upload custom telemetry_log.json", type=["json"])

    data = None
    demo_active = False
    if uploaded is not None:
        try:
            data = json.load(uploaded)
        except Exception:
            st.sidebar.error("Invalid JSON file")
            data = None
    if data is None:
        path = find_log_path()
        if path is not None:
            with open(path) as f:
                data = json.load(f)
        else:
            data = mock_data()
            demo_active = True

    if demo_active:
        st.info("Simulated demo data is active (no telemetry_log.json found).")
    st.caption(f"Target S-Box: {str(data.get('sbox', 'unknown')).upper()}")

    hist = pd.DataFrame(data["history"])
    lib = pd.DataFrame(data["gene_library"])

    # KPI row
    c1, c2, c3, c4 = st.columns(4)
    c1.metric("Epochs", data.get("epochs", len(hist)))
    c2.metric("Best AND count", data.get("best_and_count"))
    c2b = c2
    # and_depth from last history if present
    last_depth = None
    if not hist.empty and "best_and_depth" in hist.columns:
        last_depth = int(hist["best_and_depth"].iloc[-1])
    c2.metric("Best AND depth", last_depth)
    c3.metric("gene_library size", len(lib))
    c4.metric("Total rejected", int(hist["rejected"].iloc[-1]) if not hist.empty else 0)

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

    # Benchmark report
    report_path = None
    for cand in ["docs/BENCHMARK_REPORT.md", os.path.join("..", "docs", "BENCHMARK_REPORT.md"), "BENCHMARK_REPORT.md"]:
        if os.path.exists(cand):
            report_path = cand
            break
    if report_path:
        with st.expander("Full Cryptographic Audit Report"):
            with open(report_path) as f:
                st.markdown(f.read())

    # Circuit DNA inspector
    st.subheader("Circuit DNA Assembly Inspector")
    bc = data.get("best_circuit")
    if bc:
        st.json(bc)
    else:
        st.write("No circuit data")


if __name__ == "__main__":
    main()
