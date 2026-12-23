| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 64.8 | 126.5 | 390.3 | 3.9 | 9.2 | 117.2 | 3.8 | 274 |
| empty call with one question to the app | 3000 | 137.5 | 211.0 | 383.8 | 8.9 | 11.7 | 94.7 | 67.3 | 300 |
| rule action | 3000 | 57.4 | 118.1 | 439.6 | 2.7 | 8.5 | 181.4 | 2.7 | 210 |
| simulation step, 1 vehicle | 3000 | 82.9 | 149.9 | 473.0 | 9.3 | 12.4 | 76.5 | 8.4 | 334 |
| simulation step, 50 vehicles | 3000 | 123.1 | 202.4 | 420.7 | 42.1 | 64.1 | 234.7 | 42.1 | 4985 |
| check, 5,000 pieces in the call | 30 | 23787.0 | 26297.9 | 26297.9 | 23332.6 | 25309.3 | 25309.3 | 23311.7 | 3637629 |
| check, 20,000 pieces in the call | 10 | 148276.4 | 170087.5 | 170087.5 | 222572.4 | 252350.8 | 252350.8 | 143370.0 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 164946.1 | 434350.3 | 434350.3 | 41340.6 | 80314.2 | 80314.2 | 164841.8 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 141859.8 | 758640.1 | 758640.1 | 53514.5 | 106296.6 | 106296.6 | 141665.0 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 300229.1 | 337471.9 | 337471.9 | 8888.8 | 9960.0 | 9960.0 | 300093.0 | 3460259 |
| loop of 10,000,000 rounds | 3 | 188717.9 | 189237.4 | 189237.4 | 181256.4 | 186043.6 | 186043.6 | 188565.9 | 210000275 |
| native check, 5000 pieces, us: 106.2 | 149.8 | 149.8 |
| native check, 20000 pieces, us: 391.1 | 490.1 | 490.1 |

Provisional run on a busy machine, not in the reference profile; exit code 0.
