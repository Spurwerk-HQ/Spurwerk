| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 40.6 | 261.9 | 2449.5 | 2.6 | 12.2 | 443.0 | 2.6 | 274 |
| empty call with one question to the app | 3000 | 84.5 | 360.1 | 3120.1 | 6.2 | 27.8 | 571.6 | 40.7 | 300 |
| rule action | 3000 | 42.1 | 102.7 | 633.5 | 2.5 | 8.0 | 45.1 | 2.4 | 210 |
| simulation step, 1 vehicle | 3000 | 44.2 | 270.1 | 3445.3 | 8.7 | 19.0 | 210.5 | 3.9 | 334 |
| simulation step, 50 vehicles | 3000 | 95.2 | 423.9 | 7881.6 | 45.8 | 171.0 | 928.7 | 45.7 | 4985 |
| check, 5,000 pieces in the call | 30 | 29255.8 | 40990.5 | 40990.5 | 29734.3 | 113140.2 | 113140.2 | 28225.5 | 3637629 |
| check, 20,000 pieces in the call | 10 | 182713.7 | 259107.0 | 259107.0 | 195311.2 | 221666.6 | 221666.6 | 180771.2 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 37627.3 | 78423.0 | 78423.0 | 35584.6 | 54521.4 | 54521.4 | 37516.5 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 34663.1 | 73345.4 | 73345.4 | 36747.5 | 58489.1 | 58489.1 | 34549.3 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 247013.1 | 280218.7 | 280218.7 | 10370.5 | 10508.6 | 10508.6 | 246913.7 | 3460259 |
| loop of 10,000,000 rounds | 3 | 283487.7 | 301125.6 | 301125.6 | 286603.1 | 296858.4 | 296858.4 | 283303.5 | 210000275 |
| native check, 5000 pieces, us: 112.7 | 148.6 | 148.6 |
| native check, 20000 pieces, us: 442.1 | 8127.8 | 8127.8 |

Provisional run 1 on a busy machine, not in the reference profile: 18,7 s, other programs used 94 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 6,6 s; exit code 0.
