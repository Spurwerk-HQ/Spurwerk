# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

"""Runs a script with CPython behind the spike's script world.

Every module a script may import is imported here, because the component resolves imports only while
it is built. The clock, sleeping and the start of the random numbers come from the app.
"""

import collections
import dataclasses
import functools
import gc
import itertools
import json
import math
import random
import statistics
import sys
import time
import types
import typing

import wit
from componentize_py_types import Err
from wit.imports.spwk.script_v1 import app

SCRIPT = "script.py"


class _Output:
    """Sends what a script prints to the app, one line at a time."""

    def __init__(self) -> None:
        self._pending = ""

    def write(self, text: str) -> int:
        self._pending += text
        *lines, self._pending = self._pending.split("\n")
        for line in lines:
            app.print(line + "\n")
        return len(text)

    def flush(self) -> None:
        if self._pending:
            app.print(self._pending)
            self._pending = ""


def _drive(vehicle: int, speed_step: int) -> None:
    try:
        app.drive(vehicle, speed_step)
    except Err as refusal:
        raise RuntimeError(refusal.value) from None


def _spwk_module() -> types.ModuleType:
    module = types.ModuleType("spwk")
    module.drive = _drive
    module.stop = app.stop
    module.is_free = app.is_free
    module.wait_free = app.wait_free
    module.wait_ms = app.wait_ms
    module.now_ms = app.now_ms
    return module


def _app_seconds() -> float:
    return app.now_ms() / 1000


def _app_sleep(seconds: float) -> None:
    app.wait_ms(int(seconds * 1000))


time.time = time.monotonic = time.perf_counter = _app_seconds
time.sleep = _app_sleep
sys.modules["spwk"] = _spwk_module()
gc.disable()


def _line_of(error: BaseException) -> int:
    if isinstance(error, SyntaxError):
        return error.lineno or 0
    line = 0
    step = error.__traceback__
    while step is not None:
        if step.tb_frame.f_code.co_filename == SCRIPT:
            line = step.tb_lineno
        step = step.tb_next
    return line


@wit.guest
class Runner(wit.WorldExports):
    """The script world's implementation."""

    def run(self, source: str, seed: int, memory_limit: int) -> None:
        random.seed(seed)
        output = _Output()
        sys.stdout = sys.stderr = output
        try:
            exec(compile(source, SCRIPT, "exec"), {"__name__": "__main__"})
        except BaseException as error:
            raise Err(wit.Failure(_line_of(error), type(error).__name__, str(error))) from None
        finally:
            output.flush()
