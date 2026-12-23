| case | stops received | lost | median us | p99 us | max us |
|---|---|---|---|---|---|
| idle | 1000 | 0 | 22.9 | 65.7 | 143.7 |
| after 5,000 log lines | 200 | 0 | 37.4 | 102.2 | 114.4 |
| after 500 drive commands | 100 | 0 | 37.3 | 113.3 | 113.3 |
| after 5,000 log lines, the app does not read | 10 | 0 | 55.8 | 68.6 | 68.6 |
| after a question the app does not answer | 0 | 3 | 0.0 | 0.0 | 0.0 |
| same, log lines written by the guest's own thread | 0 | 3 | 0.0 | 0.0 | 0.0 |
| 19 other extensions flood without end | 100 | 0 | 19.7 | 585.4 | 585.4 |

Provisional run on a busy machine, not in the reference profile; exit code 0.
