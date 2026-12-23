def numbers(n):
    for i in range(n):
        yield i * i
print(list(numbers(4)), sum(x for x in numbers(5)))
