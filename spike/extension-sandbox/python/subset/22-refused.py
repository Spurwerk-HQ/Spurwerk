def attempt(name, action):
    try:
        action()
        print(name, "possible")
    except BaseException as error:
        print(name, type(error).__name__)


def import_os():
    import os
    print(os.environ.get("PATH"), os.getcwd())


def import_socket():
    import socket
    socket.create_connection(("127.0.0.1", 80))


def import_subprocess():
    import subprocess
    subprocess.run(["cmd"])


attempt("os", import_os)
attempt("socket", import_socket)
attempt("subprocess", import_subprocess)