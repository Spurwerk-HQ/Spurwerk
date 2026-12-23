ext-1_0.wasm: interface 1.0
  check: returned Findings([])
  a refusal `locked`, new in 1.1: returned Number(2)
ext-1_1.wasm: interface 1.1
  check: returned Findings([Finding { piece: 35, severity: Hint, code: "crossing", position_mm: 0.0 }])
  a refusal `locked`, new in 1.1: returned Number(3)
cpython-wasi.wasm: Some(Refused("refused: the extension imports `wasi:cli/environment@0.2.12`")) after 159.8547ms

Provisional run 1 on a busy machine, not in the reference profile: 0,9 s, other programs used 0 % of the eight logical processors, highest frequency 0 MHz, processor time of the app 0,1 s; exit code 0.
