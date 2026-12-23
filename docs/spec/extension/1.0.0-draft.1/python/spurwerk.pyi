# SPDX-License-Identifier: MIT OR Apache-2.0
# SPDX-FileCopyrightText: The Spurwerk contributors

"""The app's own module for user scripts.

Blocks, turnouts, signals, routes, accessories, power districts and trains are given by their names
in the Project. When the app refuses a call, the call raises RuntimeError, whose first argument is
the name of the refusal in the interface, such as "not-held" or "unknown-object".
"""

type Value = float | int | bool | str | list[float] | list[int] | list[bool] | list[str]
type Event = tuple[str, ...]


def parameter(name: str) -> Value:
    """Return a parameter as the user set it; an object is given by its name."""

def answer(result: bool) -> None:
    """Give the answer of a condition. The last call counts; without one the condition fails."""


def elapsed() -> float:
    """Return the seconds since the session started."""

def clock() -> tuple[int, int, int, int] | None:
    """Return day, hour, minute and second of the fast clock, or None without one."""

def wait(seconds: float) -> None:
    """Wait for this many seconds of the session."""

def wait_for(*events: Event, timeout: float | None = None) -> Event | None:
    """Wait for the first of the events and return it, or None after the timeout in seconds.

    An event that is already so counts at once.
    """


def block_free(block: str) -> Event:
    """Return the event that the block is reported free."""

def block_occupied(block: str) -> Event:
    """Return the event that the block is occupied."""

def train_in_block(train: str, block: str) -> Event:
    """Return the event that the train is in the block."""

def train_standing(train: str) -> Event:
    """Return the event that the train stands still."""

def turnout_confirmed(turnout: str, position: str) -> Event:
    """Return the event that feedback confirms the position."""

def route_set(route: str) -> Event:
    """Return the event that the route is set."""

def route_released(route: str) -> Event:
    """Return the event that the route is released."""

def signal_may_pass(signal: str) -> Event:
    """Return the event that a train may pass the signal."""


def is_free(block: str) -> bool:
    """Return whether the block is reported free; False while that is not known."""

def train_in(block: str) -> str | None:
    """Return the train that is in the block or has reserved it."""

def turnout_position(turnout: str) -> str | None:
    """Return the confirmed position, or None while there is none."""

def may_pass(signal: str) -> bool:
    """Return whether a train may pass; False while the aspect is not known."""

def aspect(signal: str) -> str:
    """Return the ID of the aspect in the signal system."""

def route_state(route: str) -> str:
    """Return "idle", "requested", "set", "occupied" or "other"."""

def trains() -> list[str]:
    """Return the names of the trains in operation."""

def train_block(train: str) -> str | None:
    """Return the block the train is in, or None while that is not known."""

def train_speed(train: str) -> float:
    """Return the speed in km/h at full scale."""

def is_power_on() -> bool:
    """Return whether track power is on everywhere."""

def is_simulated() -> bool:
    """Return whether the whole session runs on the virtual layout."""


def take_train(train: str) -> None:
    """Take a train over. Every other command for a train needs this first."""

def return_train(train: str) -> None:
    """Give a train back; one that still moves is stopped."""

def drive(train: str, speed: float, backwards: bool = False) -> None:
    """Drive at a share of the train's highest speed, from 0 to 1."""

def drive_km_h(train: str, speed: float, backwards: bool = False) -> None:
    """Drive at a speed in km/h at full scale; the train needs a speed profile."""

def stop_train(train: str) -> None:
    """Stop the train."""

def set_function(train: str, number: int, on: bool) -> None:
    """Switch a decoder function."""

def send_train(train: str, block: str) -> None:
    """Let the automation drive the train to a block."""

def set_turnout(turnout: str, position: str) -> None:
    """Set a turnout."""

def set_accessory(accessory: str, state: str) -> None:
    """Switch an accessory that is neither a turnout nor a signal."""

def request_route(route: str, train: str | None = None) -> None:
    """Request a route, for a train if one is given."""

def release_route(route: str) -> None:
    """Release a route."""

def switch_power_off(district: str | None = None) -> None:
    """Switch track power off, in one power district or everywhere."""

def emergency_stop() -> None:
    """Trigger the emergency stop, which also ends the script."""


def random() -> float:
    """Return a random number from 0 up to, but not including, 1."""

def random_int(lowest: int, highest: int) -> int:
    """Return a random whole number, both limits included."""
