# The Python subset for user scripts

> **Doc type:** Living spec — pre-release draft (ADR-0059). Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Extension interface](../README.md) · [Module `spurwerk`](spurwerk.pyi)

The script language that ships with Spurwerk is the part of Python 3 on this page. A script that keeps
to it gives the same results with every interpreter the app may use. The app checks a script before
it runs and names every line that uses something else.

What the lists leave out is not part of the subset, even if it happens to work. The lists rest on
the documentation of Monty 1.8.0-beta.4, read on 2026-12-23. That day every name and construct
listed gave the same output in a short test on that version and on CPython 3.13.14. They are checked
again on the first stable Monty 1.8 and with CPython 3.15.

## 1. A script

A script runs from top to bottom and waits where it calls `wait` or `wait_for`:

```python
import spurwerk

train = spurwerk.parameter("train")
stops = ["Upper station", "Lower station"]

spurwerk.take_train(train)
for journey in range(spurwerk.parameter("journeys")):
    destination = stops[journey % len(stops)]
    spurwerk.send_train(train, destination)
    if spurwerk.wait_for(spurwerk.train_in_block(train, destination), timeout=120) is None:
        print(f"{train} did not reach {destination} in time")
        break
    spurwerk.wait_for(spurwerk.train_standing(train))
    spurwerk.wait(spurwerk.random_int(20, 40))
spurwerk.return_train(train)
```

The user starts it, or an event rule does. As a condition of an event rule, a script gives its
answer with `spurwerk.answer(…)`; it can read the state then, but not wait or send commands.

`print` writes to the log of the script. The parameters of a script are declared like those of an
extension ([interface §3](../README.md#3-manifest)).

## 2. The language

**Included:**

- Numbers, strings, bytes, lists, tuples, dictionaries in insertion order, sets, ranges, slices and
  comprehensions; f-strings; `:=`; unpacking; `del`; `assert`.
- `if`, `for`, `while`, `break`, `continue`, `else` on loops, `match`, `with`,
  `try` / `except` / `else` / `finally`, `raise`, `raise … from …`.
- Functions with default, keyword-only, `*args` and `**kwargs` parameters, `lambda`, closures,
  `global`, `nonlocal`, decorators, generators with `yield` and `yield from`.
- Classes with at most one base class, `super()`, `property`, `classmethod`, `staticmethod`,
  dataclasses, and the special methods `__init__`, `__repr__`, `__str__`, `__eq__`, `__hash__`,
  `__len__`, `__getitem__`, `__setitem__`, `__delitem__`, `__contains__`, `__iter__`, `__next__`,
  `__call__`, `__enter__`, `__exit__`, `__bool__` and those of arithmetic.
- The built-in exceptions, and type hints, which are not checked.

**Left out:**

- Exception classes of the script's own, several base classes, metaclasses, the comparison methods
  `__lt__`, `__le__`, `__gt__` and `__ge__`, and `__getattr__` with its relatives.
- `async` and `await`, `except*`, `type` aliases, template strings.
- `exec`, `eval`, `compile`, `globals`, `locals`, `open`, `input` and `__import__`.
- `close()` and `throw()` of a generator. The `finally` part of a generator that is not run to its
  end does not run.
- Imports of anything but the modules of §3 and §4.

**With care:**

- Functions of `spurwerk` can be called from ordinary functions only, not from a special method, the
  `key` of a sort, or a function handed to `functools`, `itertools`, `json`, `copy` or `bisect`.
- `enumerate`, `zip` and `reversed` go through their input at once, so they need one that ends.

## 3. The standard library

| Module | Included |
|---|---|
| `bisect` | All functions |
| `collections` | `Counter`, `defaultdict`, `deque`, `namedtuple` |
| `copy` | `copy`, `deepcopy` |
| `dataclasses` | `dataclass` with `eq` and `frozen`, `field` with `default` and `default_factory`, `__post_init__`, `is_dataclass` |
| `datetime` | §3.2 |
| `decimal` | §3.3 |
| `functools` | `cache`, `lru_cache`, `partial`, `reduce` |
| `heapq` | All functions |
| `itertools` | All functions |
| `json` | `dumps` without `cls`, `loads` without `cls`, `object_hook` and other hooks, `JSONDecodeError` |
| `math` | All functions and constants |
| `operator` | All functions |
| `re` | §3.1 |
| `statistics` | `fmean`, `mean`, `median`, `median_low`, `median_high`, `mode`, `multimode`, `pstdev`, `pvariance`, `quantiles`, `stdev`, `variance`, `StatisticsError`; without `Decimal` values |
| `string` | The constants, `capwords` |
| `textwrap` | `dedent`, `fill`, `indent`, `shorten`, `wrap` |
| `typing` | The names used in type hints; without `NamedTuple`, `NewType` and `TypedDict` |

"All" means what both interpreters have; the conformance suite holds the exact names and the app's
checker reads them from the same list. There is no `random`, `time` or `asyncio`: §4 replaces them.

### 3.1 `re`

- Included: `compile`, `search`, `match`, `fullmatch`, `findall`, `finditer`, `sub`, `split`,
  `escape`, the flags `I`, `M`, `S` and `X`, and on a match `group`, `groups`, `groupdict`, `start`,
  `end` and `span`.
- `finditer` finds everything before it returns. Go through its result; do not call `next` on it.
- `pos` and `endpos` only with `search`, `match` and `fullmatch` of a compiled pattern.
- Left out: `subn`, `expand`, `lastindex`, `groupindex`, the flags `A`, `L`, `U` and `DEBUG`, a
  repetition of a lookaround or of an empty group, and groups nested 64 deep or more.
- `\s` may or may not match the control characters U+001C to U+001F.
- A pattern that needs too many attempts ends with an error instead of running on.

### 3.2 `datetime`

- Included: `date`, `datetime`, `time`, `timedelta`, `timezone` with their arithmetic, comparisons,
  `isoformat`, `fromisoformat`, `strftime`, `datetime.strptime`, `replace` and `weekday`.
- Left out, because they read the computer's clock or time zone: `now`, `today`, `utcnow`,
  `fromtimestamp`, `utcfromtimestamp`, `astimezone()` without an argument, and `timestamp()`
  without a time zone. `spurwerk.clock` gives the fast clock and `spurwerk.elapsed` the time of the
  session.
- `fromisoformat` reads only the form with separators, such as `2026-05-17T08:30:00`, with at most
  six digits after the seconds.
- `strptime` may accept more than Python does, such as a year with fewer than four digits. `fold` and
  `date.strptime` are left out.

### 3.3 `decimal`

- Included: `Decimal`, `Context`, `getcontext`, `setcontext`, `localcontext`, the rounding modes and
  the signals.
- Left out: classes derived from `Decimal`, numbers of more than 4300 digits, and the type of the
  result of `as_tuple()`.
- `json.dumps` does not take a `Decimal`; turn it into a string first.

## 4. The module `spurwerk`

[`spurwerk.pyi`](spurwerk.pyi) lists its functions; editors can use the file for completion.

- Objects are given by their names in the Project. A name that fits no object, or several of the
  kind, is refused.
- `wait_for` returns the event that happened. Without a `timeout` it waits until the session ends.
- When the app refuses a call, the call raises `RuntimeError`. Its first argument is the name of the
  refusal in the interface:

  ```python
  try:
      spurwerk.request_route("Entry track 2")
  except RuntimeError as refusal:
      if refusal.args[0] != "locked":
          raise
  ```

  A script that does not handle a refusal ends, and the runtime stops the trains it holds.
- Random numbers and time come only from here, so a recorded session replays exactly.

## 5. What is not promised

The texts of errors, tracebacks, the `repr` of functions and objects, hash values, the order of a
set, how much memory a value takes, and how fast a script runs.
