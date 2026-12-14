# Packet Chess: Self-Evolving PoUW Blockchain Simulation

A deterministic, self-evolving Proof-of-Useful-Work (PoUW) blockchain simulation for
ZKP-friendly bitsliced S-Box synthesis, formal equivalence verification, and side-channel resistance.

## Overview

Packet Chess simulates miners that perform useful work: synthesizing bitsliced boolean circuits
for cryptographic S-Boxes (PRESENT, Ascon, AES) with minimal multiplicative complexity. Winning
circuits are committed on-chain, expanding a `gene_library` of reusable macro-gadgets with
micro-royalty payouts.

## Technical Highlights

### Bitsliced S-Box Synthesis
S-Boxes are implemented as straight-line boolean circuits over bit-planes (`u16`/`u64`), enabling
SIMD-style parallel evaluation of many inputs.

### Multiplicative Complexity Minimization
Stage 1 of the Boyar–Peralta heuristic minimizes AND-gate count and AND-depth (multiplicative
complexity), critical for ZKP/R1CS cost.

### Boyar–Peralta Two-Stage Evolution
- Stage 1: mutate/splice candidate DNA and `gene_library` gadgets to minimize AND gates/depth.
- Stage 2: Shortest Linear Program (SLP) compression to minimize XOR wiring and remove dead code.

### Welch's t-test Side-Channel Auditing
`verifier.rs` computes Welch's t-test (`|t| < 4.5`) over simulated Hamming-weight power traces
comparing fixed vs. random secret inputs, rejecting leaking circuits.

### On-Chain gene_library
`ChainState` tracks `gene_library: HashMap<String, GadgetRecord>` with `id`, `instructions`,
`discoverer_id`, `and_cost`, `reuse_count`, and micro-royalty payouts. `NextEpochMutation` is
seeded by SHA-256 of the winning DNA. 100-block shadow-epoch burn-in precedes full upgrades.
Goldilocks difficulty rules adapt to circuit quality.

## Quickstart

```bash
cargo run --release -- --epochs 50 --output telemetry_log.json
cargo test --test adversarial_suite
python3 -m py_compile dashboard/dashboard.py
cd dashboard && streamlit run dashboard.py -- --demo
```

## Agents
Honest Explorers, Architect Nodes, Transaction Generators, and Red-Team Hackers
(side-channel leakers, Goodhart no-op spammers, invalid-board griefers) exercise the verifier.

## License
MIT
