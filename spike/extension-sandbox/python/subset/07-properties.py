class T:
    def __init__(self):
        self._v = 1
    @property
    def v(self):
        return self._v
    @staticmethod
    def s():
        return 2
    @classmethod
    def c(cls):
        return cls.__name__
print(T().v, T.s(), T.c())
