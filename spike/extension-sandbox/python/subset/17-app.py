import spwk
start = spwk.now_ms()
spwk.wait_ms(500)
print(spwk.now_ms() - start, spwk.is_free(2), spwk.is_free(3))
spwk.drive(3, 20)
spwk.stop(3)
