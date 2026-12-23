def f(a, b=2, *args, c, d=4, **kwargs):
    return a, b, args, c, d, kwargs

print(f(1, c=3), f(1, 2, 3, 4, c=5, e=6))
def counter():
    n = 0
    def step():
        nonlocal n
        n += 1
        return n
    return step
s = counter()
s()
print(s(), (lambda x: x + 1)(2))
