class Vehicle:
    count = 0
    def __init__(self, name):
        self.name = name
        Vehicle.count += 1
    def __repr__(self):
        return f'Vehicle({self.name})'
    def __eq__(self, other):
        return self.name == other.name
v = Vehicle('V 100')
print(v, Vehicle.count, v == Vehicle('V 100'), isinstance(v, Vehicle), hasattr(v, 'x'))
