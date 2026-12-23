def f(x):
    match x:
        case 0:
            return 'zero'
        case [a, b]:
            return a + b
        case {'k': v}:
            return v
        case _:
            return 'other'
print(f(0), f([1, 2]), f({'k': 7}), f('x'))
