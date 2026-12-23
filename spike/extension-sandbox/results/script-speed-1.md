| script | interpreter | median ms of 3 | fuel |
|---|---|---|---|
| empty | Monty | 0.24 | 51220 |
| fib | Monty | 720.75 | 161126120 |
| loop | Monty | 1167.43 | 501529726 |
| objects | Monty | 798.89 | 138394128 |
| rule | Monty | 6.70 | 1367762 |
| empty | CPython | 1.23 | 230066 |
| fib | CPython | 321.64 | 68552549 |
| loop | CPython | 4023.07 | 807524230 |
| objects | CPython | 148.89 | 40224012 |
| rule | CPython | 31.20 | 1963344 |

Provisional run 1 on a busy machine, not in the reference profile: 35,5 s, other programs used 89 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 27,0 s; exit code 0.
