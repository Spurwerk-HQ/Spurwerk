| script | interpreter | median ms of 3 | fuel |
|---|---|---|---|
| empty | Monty | 0.25 | 51220 |
| fib | Monty | 267.40 | 161126120 |
| loop | Monty | 822.73 | 501529726 |
| objects | Monty | 1290.58 | 138394128 |
| rule | Monty | 6.38 | 1367762 |
| empty | CPython | 0.97 | 230066 |
| fib | CPython | 130.41 | 68552549 |
| loop | CPython | 2751.71 | 807524230 |
| objects | CPython | 158.94 | 40224012 |
| rule | CPython | 10.55 | 1963344 |

Provisional run 2 on a busy machine, not in the reference profile: 27,6 s, other programs used 83 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 28,8 s; exit code 0.
