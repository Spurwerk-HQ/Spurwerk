| transport | bytes | median us | p99 us | max us |
|---|---|---|---|---|
| standard pipes | 16 | 13.1 | 37.5 | 79250.1 |
| standard pipes | 1024 | 18.7 | 55.5 | 1161.5 |
| standard pipes | 65536 | 367.8 | 971.3 | 2745.0 |
| standard pipes | 1048576 | 5451.3 | 7120.4 | 7120.4 |
| interprocess socket | 16 | 21.2 | 81.7 | 907.5 |
| interprocess socket | 1024 | 33.0 | 151.6 | 755.1 |
| interprocess socket | 65536 | 301.4 | 699.8 | 3175.8 |
| interprocess socket | 1048576 | 5091.1 | 5530.7 | 5530.7 |

A process of this program that ends at once, us: 153031.5 | 392339.9 | 392339.9

Provisional run 2 on a busy machine, not in the reference profile: 7,5 s, other programs used 97 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 1,6 s; exit code 0.
