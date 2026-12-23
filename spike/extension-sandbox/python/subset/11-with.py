class C:
    def __enter__(self):
        print('in')
        return 5
    def __exit__(self, *args):
        print('out')
        return False
with C() as c:
    print(c)
