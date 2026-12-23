| script | same | Monty | CPython |
|---|---|---|---|
| 01-values | yes | finished | finished |
| 02-strings | yes | finished | finished |
| 03-collections | yes | finished | finished |
| 04-functions | yes | finished | finished |
| 05-classes | yes | finished | finished |
| 06-inheritance | yes | finished | finished |
| 07-properties | yes | finished | finished |
| 08-dataclass | yes | finished | finished |
| 09-exceptions | yes | finished | finished |
| 10-generators | yes | finished | finished |
| 11-with | yes | finished | finished |
| 12-match | yes | finished | finished |
| 13-modules | yes | finished | finished |
| 14-random | yes | finished | finished |
| 15-time | yes | finished | finished |
| 16-monotonic | yes | finished | finished |
| 17-app | yes | finished | finished |
| 18-error | yes | NameError in line 2: name 'missing' is not defined | NameError in line 2: name 'missing' is not defined |
| 19-syntax | NO | SyntaxError in line 2: Expected `:`, found newline | Failed("wasm trap: wasm `unreachable` instruction executed") |
```

--- CPython
```
| 20-decorator | yes | finished | finished |
| 21-types | yes | finished | finished |
| 22-refused | NO | finished | Failed("wasm trap: wasm `unreachable` instruction executed") |
```
os RuntimeError
socket ModuleNotFoundError
subprocess ModuleNotFoundError

--- CPython
None /
os possible
```
| 23-files | NO | finished | Failed("wasm trap: wasm `unreachable` instruction executed") |
```
PermissionError

--- CPython
```
| 24-itertools | yes | finished | finished |
| 25-many-objects | yes | finished | finished |
| 26-imported-later | yes | finished | finished |

Provisional run 1 on a busy machine, not in the reference profile: 5,6 s, other programs used 38 % of the eight logical processors, highest frequency 4300 MHz, processor time of the app 23,0 s; exit code 0.
