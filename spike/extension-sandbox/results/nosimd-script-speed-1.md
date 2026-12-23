| script | interpreter | median ms of 3 | fuel |
|---|---|---|---|
| empty | Monty | 0.28 | 51495 |
| fib | Monty | 339.96 | 162387984 |
| loop | Monty | 732.78 | 504230457 |
| objects | Monty | 461.45 | 139597718 |
| rule | Monty | 5.23 | 1373162 |
| empty | CPython | 0.88 | 230066 |
| fib | CPython | 97.17 | 68552549 |
| loop | CPython | 1970.93 | 807524230 |
| objects | CPython | 120.24 | 40224012 |
| rule | CPython | 9.27 | 1963344 |

Provisional run on a busy machine, not in the reference profile, Monty with vector instructions switched off; exit code 0.
