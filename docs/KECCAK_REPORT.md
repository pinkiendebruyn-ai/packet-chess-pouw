# Benchmark Report: Packet Chess PoUW (KECCAK)

## Executive Summary

| Metric | Value |
|---|---|
| Genesis AND count | 96 |
| Final AND count | 5 |
| Multiplicative Complexity Reduction | 94.8% |
| Final AND depth | 1 |
| Accepted blocks | 50 |
| Rejected blocks | 150 |
| Max Welch |t| | 1.705 |

## Epoch Milestones

| Epoch | AND count | AND depth | gene_lib |
|---|---|---|---|
| 0 | 5 | 1 | 36 |

## Top Gadgets Leaderboard

| id | and_cost | reuse_count | discoverer |
|---|---|---|---|
| M248800eb | 1 | 49 | honest_0 |
| M383b4599 | 1 | 49 | honest_0 |
| M709bd9a6 | 1 | 49 | honest_0 |
| M6c9fa5b0 | 1 | 49 | honest_0 |
| M002b0003 | 1 | 49 | honest_0 |
| Mb17fe14f | 1 | 49 | honest_0 |
| G114e8aa9 | 5 | 49 | honest_0 |
| M58784840 | 1 | 49 | honest_0 |
| Mb58f2583 | 1 | 49 | honest_0 |
| M667780bd | 1 | 49 | honest_0 |

## Adversarial Audit

- Side-Channel Leakers blocked: 50
- Goodhart No-Op Spammers blocked: 50
- Invalid-Board Griefers blocked: 50

## Primitive Targets

| Primitive | Target ANDs |
|---|---|
| PRESENT-4 | 4 |
| ASCON-5 | 5 |
| KECCAK-CHI-5 | 5 (depth 1) |
| ZKP-CUBE-8 | 11-16 |
| AES-8 | 32 |


## Verified Optimal Circuit

```
  0: Not dst=10 a=1 b=0
  1: And dst=10 a=10 b=2
  2: Xor dst=5 a=0 b=10
  3: Not dst=11 a=2 b=0
  4: And dst=11 a=11 b=3
  5: Xor dst=6 a=1 b=11
  6: Not dst=12 a=3 b=0
  7: And dst=12 a=12 b=4
  8: Xor dst=7 a=2 b=12
  9: Not dst=13 a=4 b=0
 10: And dst=13 a=13 b=0
 11: Xor dst=8 a=3 b=13
 12: Not dst=14 a=0 b=0
 13: And dst=14 a=14 b=1
 14: Xor dst=9 a=4 b=14
```
