# Benchmark Report: Packet Chess PoUW (ASCON)

## Executive Summary

| Metric | Value |
|---|---|
| Genesis AND count | 320 |
| Final AND count | 5 |
| Multiplicative Complexity Reduction | 98.4% |
| Final AND depth | 1 |
| Accepted blocks | 100 |
| Rejected blocks | 300 |
| Max Welch |t| | 2.003 |

## Epoch Milestones

| Epoch | AND count | AND depth | gene_lib |
|---|---|---|---|
| 0 | 5 | 1 | 20 |

## Top Gadgets Leaderboard

| id | and_cost | reuse_count | discoverer |
|---|---|---|---|
| M6e700476 | 1 | 79 | honest_2 |
| Mf50a4625 | 2 | 72 | honest_2 |
| Md1f385e0 | 2 | 67 | honest_2 |
| M3d3f43a5 | 2 | 66 | honest_2 |
| Md4408d7f | 1 | 66 | honest_2 |
| M628810cb | 2 | 64 | honest_2 |
| Mc8a6c4ba | 3 | 63 | honest_2 |
| M75005300 | 1 | 62 | honest_2 |
| Mff2ea346 | 1 | 60 | honest_1 |
| Macf695db | 2 | 58 | honest_2 |

## Adversarial Audit

- Side-Channel Leakers blocked: 100
- Goodhart No-Op Spammers blocked: 100
- Invalid-Board Griefers blocked: 100

## Verified Optimal Circuit

```
  0: Xor dst=4 a=4 b=0
  1: Xor dst=0 a=0 b=1
  2: Or dst=6 a=3 b=31
  3: Or dst=9 a=0 b=31
  4: Xor dst=2 a=2 b=3
  5: Xor dst=7 a=2 b=31
  6: Xor dst=8 a=1 b=31
  7: Or dst=5 a=4 b=31
  8: Not dst=5 a=5 b=0
  9: Not dst=6 a=6 b=0
 10: Not dst=9 a=9 b=0
 11: Not dst=8 a=8 b=0
 12: Not dst=7 a=7 b=0
 13: And dst=9 a=9 b=4
 14: And dst=6 a=6 b=2
 15: And dst=8 a=8 b=0
 16: And dst=7 a=7 b=1
 17: And dst=5 a=5 b=3
 18: Xor dst=4 a=4 b=6
 19: Xor dst=3 a=3 b=7
 20: Xor dst=2 a=2 b=8
 21: Xor dst=1 a=1 b=9
 22: Xor dst=0 a=0 b=5
 23: Xor dst=3 a=3 b=4
 24: Xor dst=4 a=4 b=0
 25: Xor dst=1 a=1 b=2
 26: Not dst=2 a=2 b=0
```
