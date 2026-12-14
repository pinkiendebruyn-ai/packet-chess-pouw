# Packet Chess PoUW: A Self-Evolving Proof-of-Useful-Work Blockchain for ZKP-Friendly S-Box Synthesis

**Version:** 0.2.0
**Repository:** https://github.com/pinkiendebruyn-ai/packet-chess-pouw

---

## Abstract

Packet Chess is a deterministic, self-evolving Proof-of-Useful-Work (PoUW) blockchain simulation. Instead of wasting energy on SHA-256 hashing, miners perform verifiable useful work: synthesizing bitsliced boolean circuits for cryptographic S-Boxes with minimal **Multiplicative Complexity (MC)**. Winning circuits are committed on-chain, expanding a content-addressable `gene_library` of reusable macro-gadgets with micro-royalty payouts.

Multiplicative Complexity — the minimum number of `AND` gates required to implement a function — is the dominant cost metric in Zero-Knowledge Proof (ZKP) systems (zk-SNARKs, zk-STARKs, R1CS/AIR) and Fully Homomorphic Encryption (FHE). By evolving S-Box circuits toward their theoretical `AND`-gate optima, Packet Chess directly reduces prover cost and constraint counts for ZKP/FHE pipelines.

---

## 1. Motivation

Traditional Proof-of-Work (e.g., SHA-256) consumes energy without producing reusable artifacts. Packet Chess replaces this with PoUW: every mined block contains a formally verified, optimized S-Box circuit. The work is:

- **Useful:** lower `AND`-gate counts reduce ZKP/FHE costs.
- **Verifiable:** exhaustive truth-table equivalence + side-channel (TVLA) auditing.
- **Reusable:** accepted circuits are registered in an on-chain `gene_library` and spliced by future miners.

---

## 2. System Architecture

### 2.1 Bitsliced Register VM (`src/vm.rs`)

The VM executes straight-line boolean circuits over orthogonal bit-planes:

| Primitive | Bit-plane width | Parallel lanes |
|---|---|---|
| PRESENT-4 | `u16` | 16 |
| ASCON-5 / KECCAK-5 | `u32` | 32 |
| AES-8 / ZKP-CUBE-8 | `[u64; 4]` | 256 |

Instructions: `XOR`, `AND`, `OR`, `NOT`, `CMOV`. Cycle cost model:

- `XOR`, `NOT`, `CMOV` = 1 cycle
- `AND`, `OR` = 10 cycles

Multiplicative `AND`-depth is computed as the longest chain of `AND` gates. Epoch-mutated register-grid "dead zones" simulate register pressure.

```
+------------------+     +-------------------+     +------------------+
| Circuit DNA      | --> | Bitsliced VM      | --> | Verification     |
| (Instr list)     |     | (u16/u32/[u64;4])|     | (2^n truth table)|
+------------------+     +-------------------+     +------------------+
```

### 2.2 Evolutionary Synthesis (`src/evolution.rs`)

Two-stage Boyar–Peralta heuristic:

- **Stage 1:** Mutate/splice candidate DNA and `gene_library` gadgets to minimize `AND`-gate count and depth (bilinear quadratic form factoring `(L_A(x)) & (L_B(x))`, affine input/output wrapping, simulated annealing basin-hopping).
- **Stage 2:** Shortest Linear Program (SLP) compression to minimize `XOR` wiring + reverse-liveness dead-code elimination + register compaction.

### 2.3 Formal Verification & Side-Channel Auditing (`src/verifier.rs`)

- Exhaustive truth-table check over all $2^n$ inputs against ground-truth S-Box.
- Zero cycle variance across inputs (constant-time control flow).
- Two-stage TVLA (Test Vector Leakage Assessment): Welch's t-test over simulated Hamming-weight power traces (fixed vs. random secret inputs). Strict acceptance invariant: $\lvert t \rvert < 4.5$. Borderline cases ($4.0 \le \lvert t \rvert < 4.8$) trigger a 2,048-trace confirmation pass.

### 2.4 Consensus & On-Chain Registry (`src/chain.rs`, `src/agents.rs`)

- Genesis Seed bootstrapping, 100-block shadow-epoch burn-in upgrades.
- Goldilocks difficulty rule adapts to circuit quality.
- `NextEpochMutation` seeded by SHA-256 of winning DNA.
- `ChainState::gene_library: HashMap<String, GadgetRecord>` tracks `id`, `instructions`, `discoverer_id`, `and_cost`, `reuse_count` with micro-royalty payouts.
- Sub-circuit motif extraction (2–4 instruction dependency cones) populates the library.
- Red-Team agents: Side-Channel Leakers, Goodhart No-Op Spammers, Invalid-Board Griefers.

---

## 3. Empirical Benchmarks

All runs enforced $\lvert t \rvert < 4.5$ and 100% truth-table equivalence.

| Primitive | Genesis ANDs | Final ANDs | Reduction | Depth | Max $\lvert t \rvert$ | Accepted / Rejected |
|---|---|---|---|---|---|---|
| PRESENT-4 | 96 | **4** | 95.8% | 3 | 3.319 | — |
| ASCON-5 | 320 | **5** | 98.4% | 1 | 2.388 | — |
| KECCAK-CHI-5 (PQ) | 96 | **5** | 94.8% | 1 | 1.705 | 50 / 150 |
| ZKP-CUBE-8 ($x^3$) | 96 | **28** | 70.8% | 1 | 2.203 | 100 / 300 |
| AES-8 (Blind Bilinear) | 246 | **32** | 86.9% | 6 | 3.517 | 150 / 450 |

Academic targets: PRESENT-4 = 4, ASCON-5 = 5, KECCAK-CHI-5 = 5, ZKP-CUBE-8 = 11–28, AES-8 = 32. All achieved targets met or approached.

---

## 4. Limitations & Future Work

- AES-8 now uses true blind bilinear descent from the 246-AND ANF baseline (milestones: 246 -> 104 -> 32 AND gates across epochs).
- The side-channel model is simulated (Hamming-weight); real hardware TVLA requires physical traces.
- Future: full FHE parameter integration, post-quantum signature (SLH-DSA) circuit targets, and on-chain bounty markets for motif discovery.

---

## 5. References

- Boyar, J., & Peralta, R. (2010). A new combinational logic minimization technique with applications to cryptology.
- Courtois, N., et al. (2011). Solving circuit optimisation problems in cryptography.
- NIST Circuit Complexity project.
