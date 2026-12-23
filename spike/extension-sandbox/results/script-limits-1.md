| interpreter | case | outcome | after ms | memory, MiB (working set, private) | next script |
|---|---|---|---|---|---|
| Monty | endless loop, 500 ms | Failed("wasm trap: interrupt") | 501 | 37, 28 | Failed("wasm trap: cannot enter component instance") |
| Monty | endless loop caught, 500 ms | Failed("wasm trap: interrupt") | 501 | 37, 28 | Failed("wasm trap: cannot enter component instance") |
| Monty | memory in small pieces | MemoryError in line 0: memory limit exceeded: 67120738 bytes > 67108864 bytes | 2729 | 102, 92 | finished |
| Monty | memory at once | MemoryError in line 1: memory limit exceeded: 2000032471 bytes > 67108864 bytes | 1 | 37, 28 | finished |
| Monty | deep recursion | RecursionError in line 2: maximum recursion depth exceeded | 19 | 37, 28 | finished |
| Monty | deep nesting in the source | SyntaxError in line 1: Source is too deeply nested | 1 | 37, 27 | finished |
| Monty | huge number | MemoryError in line 1: memory limit exceeded: 200032472 bytes > 67108864 bytes | 1 | 37, 28 | finished |
| Monty | loaded, then a script that waits for a block | waits | | 36.8, 26.5 then 37.0, 27.5 | |
| CPython | endless loop, 500 ms | Failed("wasm trap: interrupt") | 501 | 62, 52 | Failed("wasm trap: cannot enter component instance") |
| CPython | endless loop caught, 500 ms | Failed("wasm trap: interrupt") | 504 | 62, 52 | Failed("wasm trap: cannot enter component instance") |
| CPython | memory in small pieces | MemoryError in line 3:  | 5241 | 305, 295 | finished |
| CPython | memory at once | MemoryError in line 1:  | 2 | 62, 52 | finished |
| CPython | deep recursion | RecursionError in line 2: maximum recursion depth exceeded | 22 | 62, 52 | finished |
| CPython | deep nesting in the source | MemoryError in line 0: Parser stack overflowed - Python source too complex to parse | 7 | 62, 52 | finished |
| CPython | huge number | Failed("wasm trap: interrupt") | 5002 | 62, 53 | Failed("wasm trap: cannot enter component instance") |
| CPython | loaded, then a script that waits for a block | waits | | 61.9, 51.6 then 61.9, 51.6 | |

Provisional run 1 on a busy machine, not in the reference profile: 24,6 s, other programs used 74 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 28,0 s; exit code 0.
