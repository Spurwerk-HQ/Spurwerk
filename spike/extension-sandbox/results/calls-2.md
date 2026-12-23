| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 34.4 | 118.5 | 11388.8 | 2.2 | 15.1 | 6626.9 | 2.4 | 274 |
| empty call with one question to the app | 3000 | 79.9 | 192.9 | 9960.8 | 4.3 | 14.9 | 4783.2 | 41.4 | 300 |
| rule action | 3000 | 32.2 | 352.5 | 7848.7 | 2.0 | 21.2 | 357.0 | 2.0 | 210 |
| simulation step, 1 vehicle | 3000 | 30.9 | 98.2 | 16303.5 | 3.6 | 13.2 | 122.7 | 3.7 | 334 |
| simulation step, 50 vehicles | 3000 | 105.0 | 438.7 | 16354.9 | 50.5 | 108.5 | 8348.6 | 49.8 | 4985 |
| check, 5,000 pieces in the call | 30 | 30734.3 | 52712.7 | 52712.7 | 31836.9 | 55892.1 | 55892.1 | 30152.2 | 3637629 |
| check, 20,000 pieces in the call | 10 | 118452.6 | 158715.0 | 158715.0 | 125631.6 | 197386.6 | 197386.6 | 115800.6 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 29401.9 | 32300.2 | 32300.2 | 26989.7 | 34488.3 | 34488.3 | 29290.7 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 27999.9 | 49025.1 | 49025.1 | 29024.2 | 41328.1 | 41328.1 | 27588.7 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 225605.0 | 243580.5 | 243580.5 | 10082.4 | 10993.9 | 10993.9 | 225487.4 | 3460259 |
| loop of 10,000,000 rounds | 3 | 216594.0 | 236502.5 | 236502.5 | 218925.1 | 220316.7 | 220316.7 | 216469.3 | 210000275 |
| native check, 5000 pieces, us: 95.8 | 141.8 | 141.8 |
| native check, 20000 pieces, us: 389.6 | 613.6 | 613.6 |

Provisional run 2 on a busy machine, not in the reference profile: 17,2 s, other programs used 97 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 6,3 s; exit code 0.
