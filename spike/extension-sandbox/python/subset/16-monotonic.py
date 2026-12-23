import time
a = time.monotonic()
time.sleep(0.25)
print(time.monotonic() - a)
