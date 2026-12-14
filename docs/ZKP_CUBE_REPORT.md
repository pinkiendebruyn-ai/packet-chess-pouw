# Benchmark Report: Packet Chess PoUW (ZKP-CUBE)

## Executive Summary

| Metric | Value |
|---|---|
| Genesis AND count | 96 |
| Final AND count | 28 |
| Multiplicative Complexity Reduction | 70.8% |
| Final AND depth | 1 |
| Accepted blocks | 100 |
| Rejected blocks | 300 |
| Max Welch |t| | 2.203 |

## Epoch Milestones

| Epoch | AND count | AND depth | gene_lib |
|---|---|---|---|
| 0 | 28 | 1 | 209 |

## Top Gadgets Leaderboard

| id | and_cost | reuse_count | discoverer |
|---|---|---|---|
| M69b68daf | 1 | 99 | honest_0 |
| M6adaf5cd | 2 | 99 | honest_0 |
| Mf2f96ad0 | 1 | 99 | honest_0 |
| Mf43a99c8 | 2 | 99 | honest_0 |
| M82338168 | 1 | 99 | honest_0 |
| M55452698 | 1 | 99 | honest_0 |
| M3773d350 | 1 | 99 | honest_0 |
| M690c39ed | 1 | 99 | honest_0 |
| M1ceaec7d | 2 | 99 | honest_0 |
| M152ad202 | 1 | 99 | honest_0 |

## Adversarial Audit

- Side-Channel Leakers blocked: 100
- Goodhart No-Op Spammers blocked: 100
- Invalid-Board Griefers blocked: 100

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
  0: Xor dst=17 a=17 b=17
  1: And dst=18 a=2 b=3
  2: Xor dst=19 a=0 b=18
  3: Xor dst=20 a=19 b=4
  4: And dst=21 a=0 b=4
  5: Xor dst=22 a=20 b=21
  6: And dst=23 a=2 b=4
  7: Xor dst=24 a=22 b=23
  8: Xor dst=25 a=24 b=5
  9: And dst=26 a=2 b=5
 10: Xor dst=27 a=25 b=26
 11: And dst=28 a=3 b=5
 12: Xor dst=29 a=27 b=28
 13: And dst=30 a=4 b=5
 14: Xor dst=31 a=29 b=30
 15: Xor dst=32 a=31 b=6
 16: And dst=33 a=0 b=6
 17: Xor dst=34 a=32 b=33
 18: Xor dst=35 a=34 b=7
 19: And dst=36 a=1 b=7
 20: Xor dst=37 a=35 b=36
 21: And dst=38 a=3 b=7
 22: Xor dst=39 a=37 b=38
 23: And dst=40 a=6 b=7
 24: Xor dst=41 a=39 b=40
 25: Xor dst=8 a=41 b=17
 26: And dst=42 a=0 b=1
 27: Xor dst=43 a=42 b=3
 28: Xor dst=44 a=43 b=18
 29: Xor dst=45 a=44 b=4
 30: Xor dst=46 a=45 b=21
 31: And dst=47 a=1 b=4
 32: Xor dst=48 a=46 b=47
 33: Xor dst=49 a=48 b=23
 34: Xor dst=50 a=49 b=5
 35: Xor dst=51 a=50 b=30
 36: Xor dst=52 a=51 b=6
 37: Xor dst=53 a=52 b=33
 38: And dst=54 a=1 b=6
 39: Xor dst=55 a=53 b=54
 40: And dst=56 a=2 b=6
 41: Xor dst=57 a=55 b=56
 42: And dst=58 a=5 b=6
 43: Xor dst=59 a=57 b=58
 44: And dst=60 a=0 b=7
 45: Xor dst=61 a=59 b=60
 46: And dst=62 a=2 b=7
 47: Xor dst=63 a=61 b=62
 48: And dst=64 a=5 b=7
 49: Xor dst=65 a=63 b=64
 50: Xor dst=9 a=65 b=17
 51: And dst=66 a=0 b=2
 52: Xor dst=67 a=42 b=66
 53: Xor dst=68 a=67 b=3
 54: Xor dst=69 a=68 b=47
 55: Xor dst=70 a=69 b=23
 56: And dst=71 a=3 b=4
 57: Xor dst=72 a=70 b=71
 58: Xor dst=73 a=72 b=5
 59: And dst=74 a=0 b=5
 60: Xor dst=75 a=73 b=74
 61: Xor dst=76 a=75 b=26
 62: Xor dst=77 a=76 b=28
 63: Xor dst=78 a=77 b=30
 64: Xor dst=79 a=78 b=54
 65: Xor dst=80 a=79 b=56
 66: And dst=81 a=3 b=6
 67: Xor dst=82 a=80 b=81
 68: And dst=83 a=4 b=6
 69: Xor dst=84 a=82 b=83
 70: Xor dst=85 a=84 b=7
 71: Xor dst=86 a=85 b=62
 72: And dst=87 a=4 b=7
 73: Xor dst=88 a=86 b=87
 74: Xor dst=10 a=88 b=17
 75: And dst=89 a=0 b=3
 76: Xor dst=90 a=1 b=89
 77: Xor dst=91 a=90 b=18
 78: Xor dst=92 a=91 b=4
 79: Xor dst=93 a=92 b=21
 80: Xor dst=94 a=93 b=5
 81: Xor dst=95 a=94 b=74
 82: And dst=96 a=1 b=5
 83: Xor dst=97 a=95 b=96
 84: Xor dst=98 a=97 b=26
 85: Xor dst=99 a=98 b=33
 86: Xor dst=100 a=99 b=60
 87: Xor dst=101 a=100 b=36
 88: Xor dst=102 a=101 b=87
 89: Xor dst=103 a=102 b=64
 90: Xor dst=11 a=103 b=17
 91: And dst=104 a=1 b=2
 92: Xor dst=105 a=66 b=104
 93: Xor dst=106 a=105 b=3
 94: Xor dst=107 a=106 b=18
 95: Xor dst=108 a=107 b=47
 96: Xor dst=109 a=108 b=23
 97: Xor dst=110 a=109 b=71
 98: Xor dst=111 a=110 b=96
 99: Xor dst=112 a=111 b=26
100: Xor dst=113 a=112 b=28
101: Xor dst=114 a=113 b=30
102: Xor dst=115 a=114 b=54
103: Xor dst=116 a=115 b=56
104: Xor dst=117 a=116 b=7
105: Xor dst=118 a=117 b=60
106: Xor dst=119 a=118 b=36
107: Xor dst=120 a=119 b=38
108: Xor dst=121 a=120 b=64
109: Xor dst=122 a=121 b=40
110: Xor dst=12 a=122 b=17
111: Xor dst=123 a=104 b=3
112: And dst=124 a=1 b=3
113: Xor dst=125 a=123 b=124
114: Xor dst=126 a=125 b=4
115: Xor dst=127 a=126 b=47
116: Xor dst=128 a=127 b=23
117: Xor dst=129 a=128 b=71
118: Xor dst=130 a=129 b=5
119: Xor dst=131 a=130 b=6
120: Xor dst=132 a=131 b=33
121: Xor dst=133 a=132 b=56
122: Xor dst=134 a=133 b=58
123: Xor dst=135 a=134 b=7
124: Xor dst=136 a=135 b=38
125: Xor dst=137 a=136 b=64
126: Xor dst=13 a=137 b=17
127: Xor dst=138 a=2 b=89
128: Xor dst=139 a=138 b=47
129: Xor dst=140 a=139 b=23
130: Xor dst=141 a=140 b=74
131: Xor dst=142 a=141 b=96
132: Xor dst=143 a=142 b=30
133: Xor dst=144 a=143 b=6
134: Xor dst=145 a=144 b=33
135: Xor dst=146 a=145 b=54
136: Xor dst=147 a=146 b=56
137: Xor dst=148 a=147 b=83
138: Xor dst=149 a=148 b=58
139: Xor dst=150 a=149 b=38
140: Xor dst=151 a=150 b=87
141: Xor dst=152 a=151 b=64
142: Xor dst=153 a=152 b=40
143: Xor dst=14 a=153 b=17
144: Xor dst=154 a=124 b=18
145: Xor dst=155 a=154 b=4
146: Xor dst=156 a=155 b=71
147: Xor dst=157 a=156 b=26
148: Xor dst=158 a=157 b=28
149: Xor dst=159 a=158 b=30
150: Xor dst=160 a=159 b=33
151: Xor dst=161 a=160 b=56
152: Xor dst=162 a=161 b=81
153: Xor dst=163 a=162 b=83
154: Xor dst=164 a=163 b=58
155: Xor dst=165 a=164 b=62
156: Xor dst=166 a=165 b=38
157: Xor dst=15 a=166 b=17
```
