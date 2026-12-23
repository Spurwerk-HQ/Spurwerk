name = 'block'
print(f'{name!r:>10} {3.14159:.2f} {42:05d} {1234567:,} {0.25:.0%}')
print('a,b,c'.split(','), '-'.join(['x', 'y']), ' x '.strip(), 'abc'[::-1], 'abc'.upper())
print('ä€'.encode('utf-8'), len('ä€'), 'x' in 'xyz', 'abc'.find('c'), 'aXb'.replace('X', '_'))
print('%s has %d' % (name, 3), '{} {b}'.format(1, b=2))
