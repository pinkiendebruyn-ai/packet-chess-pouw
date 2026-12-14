# Benchmark Report: Packet Chess PoUW (AES)

## Executive Summary

| Metric | Value |
|---|---|
| Genesis AND count | 7168 |
| Final AND count | 32 |
| Multiplicative Complexity Reduction | 99.6% |
| Final AND depth | 6 |
| Accepted blocks | 150 |
| Rejected blocks | 450 |
| Max Welch |t| | 3.987 |

## Epoch Milestones

| Epoch | AND count | AND depth | gene_lib |
|---|---|---|---|
| 0 | 104 | 6 | 531 |
| 25 | 32 | 6 | 532 |

## Top Gadgets Leaderboard

| id | and_cost | reuse_count | discoverer |
|---|---|---|---|
| Mc8c8af84 | 2 | 149 | honest_0 |
| M79826789 | 2 | 149 | honest_0 |
| M584bf554 | 1 | 149 | honest_0 |
| Mb21d22af | 2 | 149 | honest_0 |
| Mca3fd63e | 1 | 149 | honest_0 |
| M251d026b | 1 | 149 | honest_0 |
| Md971f9a7 | 1 | 149 | honest_0 |
| Mf6aa5a30 | 2 | 149 | honest_0 |
| M493494c0 | 1 | 149 | honest_0 |
| Mad8606d7 | 2 | 149 | honest_0 |

## Adversarial Audit

- Side-Channel Leakers blocked: 150
- Goodhart No-Op Spammers blocked: 150
- Invalid-Board Griefers blocked: 150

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
  0: Xor dst=8 a=4 b=2
  1: Xor dst=9 a=7 b=1
  2: Xor dst=10 a=7 b=4
  3: Xor dst=11 a=7 b=2
  4: Xor dst=12 a=6 b=5
  5: Xor dst=13 a=12 b=0
  6: Xor dst=14 a=13 b=4
  7: Xor dst=15 a=9 b=8
  8: Xor dst=16 a=13 b=7
  9: Xor dst=17 a=13 b=1
 10: Xor dst=18 a=17 b=11
 11: Xor dst=19 a=3 b=15
 12: Xor dst=20 a=19 b=2
 13: Xor dst=21 a=19 b=6
 14: Xor dst=22 a=20 b=0
 15: Xor dst=23 a=20 b=12
 16: Xor dst=24 a=21 b=10
 17: Xor dst=25 a=0 b=24
 18: Xor dst=26 a=23 b=24
 19: Xor dst=27 a=23 b=11
 20: Xor dst=28 a=12 b=24
 21: Xor dst=29 a=9 b=28
 22: Xor dst=30 a=7 b=28
 23: And dst=31 a=15 b=20
 24: And dst=32 a=18 b=22
 25: Xor dst=33 a=32 b=31
 26: And dst=34 a=14 b=0
 27: Xor dst=35 a=34 b=31
 28: And dst=36 a=9 b=28
 29: And dst=37 a=17 b=13
 30: Xor dst=38 a=37 b=36
 31: And dst=39 a=16 b=25
 32: Xor dst=40 a=39 b=36
 33: And dst=41 a=10 b=24
 34: And dst=42 a=8 b=26
 35: Xor dst=43 a=42 b=41
 36: And dst=44 a=11 b=23
 37: Xor dst=45 a=44 b=41
 38: Xor dst=46 a=33 b=43
 39: Xor dst=47 a=35 b=45
 40: Xor dst=48 a=38 b=43
 41: Xor dst=49 a=40 b=45
 42: Xor dst=50 a=46 b=21
 43: Xor dst=51 a=47 b=27
 44: Xor dst=52 a=48 b=29
 45: Xor dst=53 a=49 b=30
 46: Xor dst=54 a=50 b=51
 47: And dst=55 a=50 b=52
 48: Xor dst=56 a=53 b=55
 49: And dst=57 a=54 b=56
 50: Xor dst=58 a=57 b=51
 51: Xor dst=59 a=52 b=53
 52: Xor dst=60 a=51 b=55
 53: And dst=61 a=60 b=59
 54: Xor dst=62 a=61 b=53
 55: Xor dst=63 a=52 b=62
 56: Xor dst=64 a=56 b=62
 57: And dst=65 a=53 b=64
 58: Xor dst=66 a=65 b=63
 59: Xor dst=67 a=56 b=65
 60: And dst=68 a=58 b=67
 61: Xor dst=69 a=54 b=68
 62: Xor dst=70 a=69 b=66
 63: Xor dst=71 a=58 b=62
 64: Xor dst=72 a=58 b=69
 65: Xor dst=73 a=62 b=66
 66: Xor dst=74 a=71 b=70
 67: And dst=75 a=73 b=20
 68: And dst=76 a=66 b=22
 69: And dst=77 a=62 b=0
 70: And dst=78 a=72 b=28
 71: And dst=79 a=69 b=13
 72: And dst=80 a=58 b=25
 73: And dst=81 a=71 b=24
 74: And dst=82 a=74 b=26
 75: And dst=83 a=70 b=23
 76: And dst=84 a=73 b=15
 77: And dst=85 a=66 b=18
 78: And dst=86 a=62 b=14
 79: And dst=87 a=72 b=9
 80: And dst=88 a=69 b=17
 81: And dst=89 a=58 b=16
 82: And dst=90 a=71 b=10
 83: And dst=91 a=74 b=8
 84: And dst=92 a=70 b=11
 85: Xor dst=93 a=90 b=91
 86: Xor dst=94 a=85 b=86
 87: Xor dst=95 a=80 b=88
 88: Xor dst=96 a=84 b=85
 89: Xor dst=97 a=77 b=87
 90: Xor dst=98 a=77 b=80
 91: Xor dst=99 a=82 b=83
 92: Xor dst=100 a=75 b=78
 93: Xor dst=101 a=81 b=82
 94: Xor dst=102 a=91 b=92
 95: Xor dst=103 a=87 b=95
 96: Xor dst=104 a=97 b=100
 97: Xor dst=105 a=79 b=93
 98: Xor dst=106 a=78 b=101
 99: Xor dst=107 a=93 b=104
100: Xor dst=108 a=89 b=104
101: Xor dst=109 a=99 b=105
102: Xor dst=110 a=96 b=105
103: Xor dst=111 a=79 b=106
104: Xor dst=112 a=108 b=109
105: Xor dst=113 a=76 b=110
106: Xor dst=114 a=106 b=110
107: Xor dst=115 a=103 b=109
108: Not dst=116 a=115 b=7
109: Xor dst=117 a=95 b=107
110: Not dst=118 a=117 b=7
111: Xor dst=119 a=111 b=112
112: Xor dst=120 a=100 b=113
113: Xor dst=121 a=98 b=113
114: Xor dst=122 a=94 b=112
115: Xor dst=123 a=111 b=120
116: Not dst=124 a=123 b=7
117: Xor dst=125 a=102 b=119
118: Not dst=126 a=125 b=7
```
