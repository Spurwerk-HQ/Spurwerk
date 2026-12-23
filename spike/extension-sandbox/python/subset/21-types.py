from typing import Optional
def f(x: int, y: Optional[str] = None) -> list[int]:
    z: int = x
    return [z]
print(f(3))
while (n := len('abc')) > 5:
    pass
print(n)
