# Packet Chess: Self-Evolving PoUW Blockchain Simulation

[![Whitepaper](https://img.shields.io/badge/Docs-Whitepaper-blue)](docs/WHITEPAPER.md)
[![Dashboard](https://img.shields.io/badge/Live-Streamlit_Dashboard-red)](https://packet-chess-pouw-xvjnrah7hmfvycubunxtry.streamlit.app/)
[![Release](https://img.shields.io/badge/Release-v0.1.0-green)](https://github.com/pinkiendebruyn-ai/packet-chess-pouw/releases/tag/v0.1.0)

A deterministic, self-evolving Proof-of-Useful-Work (PoUW) blockchain simulation for ZKP-friendly bitsliced S-Box synthesis, formal equivalence verification, and side-channel resistance.

See [docs/WHITEPAPER.md](docs/WHITEPAPER.md) for the full technical whitepaper.

## Quickstart

```bash
cargo run --release -- --epochs 50 --output telemetry_log.json
cargo test --test adversarial_suite
python3 -m py_compile dashboard/dashboard.py
```
