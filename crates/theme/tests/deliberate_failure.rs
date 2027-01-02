//! Fails on purpose.

#[test]
fn fails_on_purpose() {
  let values = [1, 2];
    assert!(values.len() == 0, "deliberate failure");
}
