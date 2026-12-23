| transport | bytes | median us | p99 us | max us |
|---|---|---|---|---|
| standard pipes | 16 | 13.1 | 43.4 | 41271.9 |
| standard pipes | 1024 | 19.7 | 79.1 | 3015.2 |
| standard pipes | 65536 | 369.4 | 607.2 | 1858.2 |
| standard pipes | 1048576 | 5738.0 | 6623.5 | 6623.5 |
| interprocess socket | 16 | 22.1 | 91.2 | 464.7 |
| interprocess socket | 1024 | 31.0 | 84.6 | 211.6 |
| interprocess socket | 65536 | 299.4 | 435.3 | 686.5 |
| interprocess socket | 1048576 | 6068.8 | 12150.5 | 12150.5 |

A process of this program that ends at once, us: 196231.0 | 848790.0 | 848790.0

Provisional run 1 on a busy machine, not in the reference profile: 9,8 s, other programs used 98 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 1,7 s; exit code 0.
