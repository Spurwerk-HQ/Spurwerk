| call | rounds | process: median us | p99 us | max us | same process: median us | p99 us | max us | in the guest: median us | fuel |
|---|---|---|---|---|---|---|---|---|---|
| empty call | 3000 | 70.3 | 128.8 | 462.2 | 4.6 | 10.7 | 66.2 | 4.5 | 274 |
| empty call with one question to the app | 3000 | 118.0 | 212.4 | 705.2 | 7.1 | 13.4 | 61.4 | 57.3 | 300 |
| rule action | 3000 | 82.5 | 164.0 | 381.2 | 7.0 | 11.6 | 94.2 | 6.2 | 210 |
| simulation step, 1 vehicle | 3000 | 77.6 | 166.9 | 543.6 | 8.4 | 14.4 | 125.1 | 6.4 | 334 |
| simulation step, 50 vehicles | 3000 | 132.1 | 208.4 | 465.7 | 42.4 | 61.6 | 150.4 | 45.6 | 4985 |
| check, 5,000 pieces in the call | 30 | 24136.1 | 26738.3 | 26738.3 | 24678.2 | 26263.7 | 26263.7 | 23430.0 | 3637629 |
| check, 20,000 pieces in the call | 10 | 89458.3 | 99370.3 | 99370.3 | 91733.4 | 95803.9 | 95803.9 | 87528.8 | 14547270 |
| check, 5,000 pieces asked in pages of 100 | 30 | 30055.2 | 31414.9 | 31414.9 | 24129.3 | 26190.5 | 26190.5 | 29903.1 | 3633982 |
| check, 5,000 pieces asked in pages of 1,000 | 30 | 23149.3 | 26805.9 | 26805.9 | 22008.1 | 24322.2 | 24322.2 | 22976.3 | 3631296 |
| check, 5,000 pieces asked one by one | 5 | 320806.6 | 376302.4 | 376302.4 | 8479.8 | 9758.9 | 9758.9 | 320702.6 | 3460259 |
| loop of 10,000,000 rounds | 3 | 132172.7 | 156636.6 | 156636.6 | 140217.0 | 148283.3 | 148283.3 | 132036.7 | 210000275 |
| native check, 5000 pieces, us: 52.6 | 98.2 | 98.2 |
| native check, 20000 pieces, us: 214.1 | 251.9 | 251.9 |

Provisional run on a busy machine, not in the reference profile; exit code 0.
