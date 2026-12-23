| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 62.5 | 135.7 | 341.8 | 3.9 | 9.1 | 37.6 | 3.9 | 274 |
| empty call with one question to the app | 3000 | 130.8 | 209.9 | 446.7 | 8.9 | 11.6 | 45.5 | 64.0 | 300 |
| rule action | 3000 | 54.8 | 108.7 | 220.9 | 2.8 | 8.4 | 49.1 | 2.6 | 210 |
| simulation step, 1 vehicle | 3000 | 79.2 | 132.5 | 434.0 | 9.3 | 12.0 | 123.2 | 7.3 | 334 |
| simulation step, 50 vehicles | 3000 | 116.1 | 188.0 | 398.6 | 42.5 | 62.2 | 139.8 | 41.9 | 4985 |
| check, 5,000 pieces in the call | 30 | 24196.0 | 25691.2 | 25691.2 | 23387.3 | 26133.0 | 26133.0 | 23692.8 | 3637629 |
| check, 20,000 pieces in the call | 10 | 151572.3 | 178548.2 | 178548.2 | 188516.2 | 212083.2 | 212083.2 | 148796.0 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 125427.7 | 230929.8 | 230929.8 | 46875.7 | 86838.1 | 86838.1 | 125314.3 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 182439.2 | 864500.8 | 864500.8 | 42144.7 | 95268.8 | 95268.8 | 182327.0 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 283610.6 | 312239.0 | 312239.0 | 8825.8 | 9933.2 | 9933.2 | 283506.8 | 3460259 |
| loop of 10,000,000 rounds | 3 | 186389.5 | 190260.3 | 190260.3 | 180993.7 | 188279.7 | 188279.7 | 186292.1 | 210000275 |
| native check, 5000 pieces, us: 54.4 | 107.6 | 107.6 |
| native check, 20000 pieces, us: 377.2 | 413.2 | 413.2 |

Provisional run on a busy machine, not in the reference profile; exit code 0.
