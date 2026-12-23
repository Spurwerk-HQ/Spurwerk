d = {'a': 1, 'b': 2}
d['c'] = 3
print(d, list(d.items()), d.get('x', 0), {**d, 'a': 9})
print([x * x for x in range(5) if x % 2], {x % 3 for x in range(9)}, {k: v for k, v in zip('ab', (1, 2))})
a, *b = [1, 2, 3]
print(a, b, (1, 2) + (3,), [1, 2, 3][-2:], sorted([3, 1, 2], reverse=True))
print(list(enumerate('ab', 1)), any([0, 1]), all([]), min(3, 1), max([4, 9]), sum([1, 2]))
