| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 45.5 | 289.4 | 786.8 | 4.8 | 15.4 | 69.1 | 4.2 | 274 |
| empty call with one question to the app | 3000 | 105.1 | 517.3 | 1382.6 | 10.7 | 38.4 | 350.9 | 53.2 | 300 |
| rule action | 3000 | 52.9 | 222.1 | 1992.9 | 4.6 | 9.7 | 57.8 | 3.9 | 210 |
| simulation step, 1 vehicle | 3000 | 52.4 | 178.5 | 499.4 | 4.8 | 14.3 | 46.3 | 4.5 | 334 |
| simulation step, 50 vehicles | 3000 | 121.4 | 326.6 | 1554.5 | 46.5 | 122.6 | 352.1 | 47.2 | 4985 |
| check, 5,000 pieces in the call | 30 | 27368.4 | 34409.7 | 34409.7 | 26541.9 | 37761.7 | 37761.7 | 26767.7 | 3637629 |
| check, 20,000 pieces in the call | 10 | 99846.5 | 103797.8 | 103797.8 | 108541.1 | 116323.2 | 116323.2 | 97988.7 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 28069.8 | 29017.2 | 29017.2 | 24600.4 | 26790.6 | 26790.6 | 27952.5 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 25754.4 | 26811.5 | 26811.5 | 25061.9 | 27834.1 | 27834.1 | 25619.0 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 315278.6 | 336539.0 | 336539.0 | 9891.1 | 9925.7 | 9925.7 | 315166.3 | 3460259 |
| loop of 10,000,000 rounds | 3 | 199298.6 | 202592.1 | 202592.1 | 201813.5 | 204275.6 | 204275.6 | 199052.3 | 210000275 |
| native check, 5000 pieces, us: 95.2 | 135.9 | 135.9 |
| native check, 20000 pieces, us: 383.1 | 517.4 | 517.4 |

Provisional run 3 on a busy machine, not in the reference profile: 15,1 s, other programs used 91 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 6,8 s; exit code 0.
