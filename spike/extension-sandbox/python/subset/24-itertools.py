import itertools
import functools
import collections
print(list(itertools.chain([1], [2])), functools.reduce(lambda a, b: a + b, [1, 2, 3]), collections.Counter('aab'))
