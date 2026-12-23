| fault | limit | outcome | after ms | memory of the process, MiB (working set, private) | called again |
|---|---|---|---|---|---|
| endless loop | 100,000,000 fuel | Failed("wasm trap: all fuel consumed by WebAssembly"); 0 logs, 0 drives refused | 98.9 | 16.9, 8.1 | Failed("wasm trap: cannot enter component instance") |
| endless loop | 100 ms | Failed("wasm trap: interrupt"); 0 logs, 0 drives refused | 101.1 | 16.7, 7.3 | Failed("wasm trap: cannot enter component instance") |
| unbounded memory | 256 MiB | Failed("wasm trap: wasm `unreachable` instruction executed"); 0 logs, 0 drives refused | 43.2 | 269.8, 262.1 | Failed("wasm trap: cannot enter component instance") |
| unbounded recursion | wasmtime's 512 KiB stack | Failed("wasm trap: call stack exhausted"); 0 logs, 0 drives refused | 3.0 | 18.1, 7.9 | Failed("wasm trap: cannot enter component instance") |
| panic | none | Failed("wasm trap: wasm `unreachable` instruction executed"); 0 logs, 0 drives refused | 0.1 | 16.8, 7.8 | Failed("wasm trap: cannot enter component instance") |
| a log line of 32 MiB | 16 MiB per host call | Failed("too much data is being copied between the host and the guest: fuel allocated for hostcalls has been exhausted"); 0 logs, 0 drives refused | 4.4 | 49.0, 40.2 | Failed("wasm trap: cannot enter component instance") |
| log flood of 1,000,000 lines | bounded queue | returned Number(1000000); 208837 logs, 0 drives refused | 259.5 | 16.8, 7.7 | returned Number(5) |
| 5,000 drive commands | 100 per second | returned Number(4900); 0 logs, 4900 drives refused | 253.6 | 16.7, 7.5 | returned Number(5) |
| a file above the size limit | 64 MiB | Some(Refused("67108865 bytes are above the limit")) | 25.7 | | |
| a file that is no component | none | Some(Refused("magic header not detected: bad magic number - expected=[\n    0x0,\n    0x61,\n    0x73,\n    0x6d,\n] actual=[\n    0x0,\n    0x0,\n    0x0,\n    0x0,\n] (at offset 0x0)")) | 34.1 | | |
| endless loop, the process's own limits off | the app kills after 200 ms | Killed | 462.2 | | |
| the process dies | none | Ended("exit code: 1") | 4.5 | | |

The neighbour that ran all the time: returned Number(9)

Provisional run 1 on a busy machine, not in the reference profile: 3,7 s, other programs used 94 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 0,8 s; exit code 0.
