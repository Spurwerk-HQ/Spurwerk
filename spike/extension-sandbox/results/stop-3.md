| case | stops received | lost | median us | p99 us | max us |
|---|---|---|---|---|---|
| idle | 1000 | 0 | 15.5 | 39.8 | 72.4 |
| after 5,000 log lines | 200 | 0 | 25.1 | 107.8 | 311.7 |
| after 500 drive commands | 100 | 0 | 22.7 | 193.9 | 193.9 |
| after 5,000 log lines, the app does not read | 10 | 0 | 32.7 | 38.2 | 38.2 |
| after a question the app does not answer | 0 | 3 | 0.0 | 0.0 | 0.0 |
| same, log lines written by the guest's own thread | 0 | 3 | 0.0 | 0.0 | 0.0 |
| 19 other extensions flood without end | 100 | 0 | 22.8 | 51.8 | 51.8 |

Provisional run 3 on a busy machine, not in the reference profile: 62,3 s, other programs used 62 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 35,7 s; exit code 0.
