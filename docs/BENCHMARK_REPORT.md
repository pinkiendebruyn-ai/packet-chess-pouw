# Benchmark Report: Packet Chess PoUW

## Executive Summary

| Metric | Value |
|---|---|
| Genesis AND count | 96 |
| Final AND count | 4 |
| Multiplicative Complexity Reduction | 95.8% |
| Final AND depth | 3 |
| Accepted blocks | 96 |
| Rejected blocks | 304 |
| Max Welch |t| | 5.120 |

## Epoch Milestones

| Epoch | AND count | AND depth | gene_lib |
|---|---|---|---|
| 0 | 4 | 3 | 33 |

## Top Gadgets Leaderboard

| id | and_cost | reuse_count | discoverer |
|---|---|---|---|
| Mcfa6f9c7 | 1 | 95 | honest_0 |
| Mf06545de | 1 | 94 | honest_0 |
| M1720bd1d | 1 | 93 | honest_0 |
| M3d5ba9ae | 1 | 93 | honest_0 |
| Mbfdf554c | 1 | 92 | honest_0 |
| Mf943faa5 | 1 | 92 | honest_0 |
| M1db589f8 | 1 | 91 | honest_0 |
| Mafad0f06 | 1 | 90 | honest_0 |
| Mc6a8edeb | 1 | 90 | honest_0 |
| M1850f6d1 | 1 | 90 | honest_0 |

## Adversarial Audit

- Side-Channel Leakers blocked: 100
- Goodhart No-Op Spammers blocked: 100
- Invalid-Board Griefers blocked: 100

## Verified Optimal Circuit

```
  0: Xor dst=8 a=1 b=2
  1: And dst=9 a=2 b=8
  2: Xor dst=10 a=3 b=9
  3: Xor dst=11 a=0 b=10
  4: And dst=9 a=8 b=10
  5: Xor dst=8 a=8 b=11
  6: Xor dst=9 a=9 b=2
  7: Not dst=16 a=0 b=0
  8: Not dst=17 a=9 b=0
  9: And dst=18 a=16 b=17
 10: Not dst=12 a=18 b=0
 11: Xor dst=13 a=8 b=12
 12: Not dst=19 a=0 b=0
 13: Xor dst=9 a=9 b=19
 14: Xor dst=14 a=13 b=9
 15: Not dst=20 a=9 b=0
 16: Not dst=21 a=8 b=0
 17: And dst=22 a=20 b=21
 18: Not dst=9 a=22 b=0
 19: Xor dst=5 a=13 b=31
 20: Xor dst=4 a=11 b=31
 21: Xor dst=15 a=10 b=9
 22: Xor dst=6 a=15 b=31
 23: Xor dst=7 a=14 b=31
```
