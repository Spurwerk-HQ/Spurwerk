import random
print(random.random(), random.randint(1, 6), random.choice([1, 2, 3]))
x = [1, 2, 3, 4, 5]
random.shuffle(x)
print(x, random.uniform(0, 1))
