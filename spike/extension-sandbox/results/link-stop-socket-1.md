| case | stops received | lost | median us | p99 us | max us |
|---|---|---|---|---|---|
| idle | 1000 | 0 | 24.0 | 71.8 | 142.8 |
| after 5,000 log lines | 200 | 0 | 37.7 | 142.4 | 145.1 |
| after 500 drive commands | 100 | 0 | 39.5 | 136.9 | 136.9 |
| after 5,000 log lines, the app does not read | 10 | 0 | 53.9 | 69.4 | 69.4 |
| after a question the app does not answer | 0 | 3 | 0.0 | 0.0 | 0.0 |
| same, log lines written by the guest's own thread | 0 | 3 | 0.0 | 0.0 | 0.0 |
| 19 other extensions flood without end | 100 | 0 | 20.3 | 310.1 | 310.1 |

Provisional run on a busy machine, not in the reference profile; exit code 0.
