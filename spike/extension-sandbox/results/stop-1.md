| case | stops received | lost | median us | p99 us | max us |
|---|---|---|---|---|---|
| idle | 1000 | 0 | 10.2 | 27.0 | 83.0 |
| after 5,000 log lines | 200 | 0 | 23.9 | 47.5 | 89.9 |
| after 500 drive commands | 100 | 0 | 25.9 | 79.3 | 79.3 |
| after 5,000 log lines, the app does not read | 10 | 0 | 31.1 | 37.3 | 37.3 |
| after a question the app does not answer | 0 | 3 | 0.0 | 0.0 | 0.0 |
| same, log lines written by the guest's own thread | 0 | 3 | 0.0 | 0.0 | 0.0 |
| 19 other extensions flood without end | 100 | 0 | 21.3 | 105.6 | 105.6 |

Provisional run 1 on a busy machine, not in the reference profile: 70,2 s, other programs used 69 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 42,0 s; exit code 0.
