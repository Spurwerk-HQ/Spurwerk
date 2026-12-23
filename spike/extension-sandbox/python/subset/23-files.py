try:
    print(open('/etc/passwd').read())
except BaseException as error:
    print(type(error).__name__)
