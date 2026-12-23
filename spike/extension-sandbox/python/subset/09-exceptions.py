def f(n):
    try:
        if n == 0:
            raise ValueError('zero')
        return 10 / (n - 1)
    except ZeroDivisionError as error:
        return str(error)
    except (ValueError, KeyError) as error:
        return type(error).__name__ + ': ' + str(error)
    finally:
        print('finally', n)
print(f(0), f(1), f(2))
