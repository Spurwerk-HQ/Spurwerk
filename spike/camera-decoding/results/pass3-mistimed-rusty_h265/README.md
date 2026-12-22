# Mistimed runs of rusty_h265

Not results. `rusty_h265` 1.0.0 returns a picture only once the next access unit has arrived, and the
spike counted it from that next access unit's arrival. The latencies here are therefore one frame
interval (40 ms at 25 fps) too low. `../pass3/` holds the repeated runs, in which a cut-off slice ends
each access unit; `examples/end_unit_check.rs` shows that this changes no sample.
