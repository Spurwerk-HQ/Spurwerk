# Camera-panel prototype

Throwaway UI prototype for the wayfinder ticket "Camera panel and the train camera in the throttle"
(R-HW-26 to R-HW-28, ADR-0044). Never merged; the result goes as text into the ticket and the docs.

- Three variants of the camera panel and of the train camera's place in the throttle, switched with
  the yellow bar at the bottom or F7 and F8: A "Overlay", B "Toolbar", C "Wall".
- Fake cameras only: a generated test picture at 25 fps, nothing leaves the process. The "Fake
  peers" window makes a camera unreachable, stop sending or lose its configuration.
- Snapshot and record keep nothing; they only change the UI state.

```powershell
cargo run --release -- --variant b --scenario stalled
cargo run --release -- --float
cargo run --release -- --shots shots
```

`windows/uia.ps1` dumps the UI Automation tree and logs live-region events of a window; the dumps of
2026-12-20 are in `results/windows/`, the screenshots in `results/shots/`.
