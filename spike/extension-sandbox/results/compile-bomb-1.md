| functions | steps | bytes | outcome | after s | highest memory, MiB (working set, private) |
|---|---|---|---|---|---|
| 1 | 1000 | 13480 | Err(Refused("no export `check-by-query` found")) | 0.09 | 23, 22 |
| 1 | 10000 | 134443 | Err(Refused("no export `check-by-query` found")) | 0.86 | 134, 270 |
| 1 | 50000 | 672043 | Err(Refused("no export `check-by-query` found")) | 4.33 | 745, 1194 |
| 1 | 500000 | 6720046 | Err(Killed) | 10.05 | 1003, 1488 |
| 100 | 5000 | 6720936 | Err(Killed) | 10.04 | 147, 219 |

Provisional run 1 on a busy machine, not in the reference profile: 26,2 s, other programs used 73 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 10,9 s; exit code 0.
