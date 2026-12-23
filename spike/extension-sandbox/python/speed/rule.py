import spwk

LIMIT = 40


def leave(vehicle, block):
    if not spwk.is_free(block):
        spwk.wait_free(block)
    for step in range(0, LIMIT, 8):
        spwk.drive(vehicle, step)
        spwk.wait_ms(100)


for vehicle, block in [(3, 7), (5, 9)]:
    leave(vehicle, block)
