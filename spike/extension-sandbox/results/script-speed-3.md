| script | interpreter | median ms of 3 | fuel |
|---|---|---|---|
| empty | Monty | 0.26 | 51220 |
| fib | Monty | 263.53 | 161126120 |
| loop | Monty | 879.94 | 501529726 |
| objects | Monty | 553.30 | 138394128 |
| rule | Monty | 5.51 | 1367762 |
| empty | CPython | 0.98 | 230066 |
| fib | CPython | 132.48 | 68552549 |
| loop | CPython | 1998.05 | 807524230 |
| objects | CPython | 133.12 | 40224012 |
| rule | CPython | 9.62 | 1963344 |

Provisional run 3 on a busy machine, not in the reference profile: 20,8 s, other programs used 78 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 29,4 s; exit code 0.
