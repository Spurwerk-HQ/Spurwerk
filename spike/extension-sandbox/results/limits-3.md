| fault | limit | outcome | after ms | memory of the process, MiB (working set, private) | called again |
|---|---|---|---|---|---|
| endless loop | 100,000,000 fuel | Failed("wasm trap: all fuel consumed by WebAssembly"); 0 logs, 0 drives refused | 94.4 | 16.8, 7.6 | Failed("wasm trap: cannot enter component instance") |
| endless loop | 100 ms | Failed("wasm trap: interrupt"); 0 logs, 0 drives refused | 100.2 | 16.7, 7.4 | Failed("wasm trap: cannot enter component instance") |
| unbounded memory | 256 MiB | Failed("wasm trap: wasm `unreachable` instruction executed"); 0 logs, 0 drives refused | 43.8 | 269.9, 262.6 | Failed("wasm trap: cannot enter component instance") |
| unbounded recursion | wasmtime's 512 KiB stack | Failed("wasm trap: call stack exhausted"); 0 logs, 0 drives refused | 3.0 | 18.2, 7.6 | Failed("wasm trap: cannot enter component instance") |
| panic | none | Failed("wasm trap: wasm `unreachable` instruction executed"); 0 logs, 0 drives refused | 0.3 | 16.6, 7.4 | Failed("wasm trap: cannot enter component instance") |
| a log line of 32 MiB | 16 MiB per host call | Failed("too much data is being copied between the host and the guest: fuel allocated for hostcalls has been exhausted"); 0 logs, 0 drives refused | 4.5 | 48.9, 40.4 | Failed("wasm trap: cannot enter component instance") |
| log flood of 1,000,000 lines | bounded queue | returned Number(1000000); 207922 logs, 0 drives refused | 300.5 | 16.6, 7.5 | returned Number(5) |
| 5,000 drive commands | 100 per second | returned Number(4900); 0 logs, 4900 drives refused | 245.6 | 16.8, 8.4 | returned Number(5) |
| a file above the size limit | 64 MiB | Some(Refused("67108865 bytes are above the limit")) | 32.8 | | |
| a file that is no component | none | Some(Refused("magic header not detected: bad magic number - expected=[\n    0x0,\n    0x61,\n    0x73,\n    0x6d,\n] actual=[\n    0x0,\n    0x0,\n    0x0,\n    0x0,\n] (at offset 0x0)")) | 30.9 | | |
| endless loop, the process's own limits off | the app kills after 200 ms | Killed | 210.7 | | |
| the process dies | none | Ended("exit code: 1") | 4.7 | | |

The neighbour that ran all the time: returned Number(9)

Provisional run 3 on a busy machine, not in the reference profile: 3,7 s, other programs used 100 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 0,8 s; exit code 0.
