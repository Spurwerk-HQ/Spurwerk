| transport | bytes | median us | p99 us | max us |
|---|---|---|---|---|
| standard pipes | 16 | 13.0 | 57.0 | 54000.0 |
| standard pipes | 1024 | 18.3 | 53.0 | 113.9 |
| standard pipes | 65536 | 366.9 | 481.8 | 903.1 |
| standard pipes | 1048576 | 5175.3 | 6032.1 | 6032.1 |
| interprocess socket | 16 | 15.4 | 47.2 | 140.2 |
| interprocess socket | 1024 | 23.5 | 65.5 | 170.6 |
| interprocess socket | 65536 | 306.2 | 432.8 | 668.9 |
| interprocess socket | 1048576 | 5155.9 | 6261.7 | 6261.7 |

A process of this program that ends at once, us: 182428.1 | 288286.7 | 288286.7

Provisional run 3 on a busy machine, not in the reference profile: 7,8 s, other programs used 94 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 1,8 s; exit code 0.
