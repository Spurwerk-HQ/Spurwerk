| case | stops received | lost | median us | p99 us | max us |
|---|---|---|---|---|---|
| idle | 1000 | 0 | 9.7 | 27.6 | 35.6 |
| after 5,000 log lines | 200 | 0 | 24.9 | 58.0 | 70.8 |
| after 500 drive commands | 100 | 0 | 20.9 | 33.0 | 33.0 |
| after 5,000 log lines, the app does not read | 10 | 0 | 33.9 | 43.4 | 43.4 |
| after a question the app does not answer | 0 | 3 | 0.0 | 0.0 | 0.0 |
| same, log lines written by the guest's own thread | 0 | 3 | 0.0 | 0.0 | 0.0 |
| 19 other extensions flood without end | 100 | 0 | 18.3 | 102.0 | 102.0 |

Provisional run 2 on a busy machine, not in the reference profile: 50,1 s, other programs used 64 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 31,2 s; exit code 0.
