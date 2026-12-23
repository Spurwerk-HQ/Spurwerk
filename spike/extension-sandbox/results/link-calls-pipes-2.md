| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 67.1 | 130.7 | 220.1 | 4.8 | 10.8 | 83.1 | 4.4 | 274 |
| empty call with one question to the app | 3000 | 110.0 | 225.7 | 413.0 | 6.6 | 14.9 | 247.2 | 53.7 | 300 |
| rule action | 3000 | 78.6 | 163.2 | 658.4 | 7.1 | 11.1 | 108.5 | 5.4 | 210 |
| simulation step, 1 vehicle | 3000 | 74.8 | 180.0 | 802.6 | 9.1 | 27.1 | 184.1 | 6.6 | 334 |
| simulation step, 50 vehicles | 3000 | 124.8 | 207.7 | 466.0 | 42.6 | 63.1 | 187.2 | 43.4 | 4985 |
| check, 5,000 pieces in the call | 30 | 25301.5 | 27470.6 | 27470.6 | 23911.7 | 27170.8 | 27170.8 | 24683.2 | 3637629 |
| check, 20,000 pieces in the call | 10 | 95439.5 | 100409.4 | 100409.4 | 93267.5 | 98496.6 | 98496.6 | 90331.6 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 28761.1 | 30714.2 | 30714.2 | 23729.1 | 26903.7 | 26903.7 | 28603.8 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 23195.1 | 27757.1 | 27757.1 | 21955.4 | 24917.3 | 24917.3 | 23006.4 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 310669.5 | 349485.8 | 349485.8 | 9029.4 | 9863.0 | 9863.0 | 310553.7 | 3460259 |
| loop of 10,000,000 rounds | 3 | 137796.3 | 153662.4 | 153662.4 | 134838.5 | 143155.5 | 143155.5 | 137665.7 | 210000275 |
| native check, 5000 pieces, us: 53.0 | 68.7 | 68.7 |
| native check, 20000 pieces, us: 219.4 | 293.1 | 293.1 |

Provisional run on a busy machine, not in the reference profile; exit code 0.
