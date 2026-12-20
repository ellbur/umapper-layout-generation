// Copied from totalmapper (src/events.rs at ece43ea). Keep it in step with
// totalmapper rather than changing it here, so the two read layouts alike.


use crate::key_codes::KeyCode;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Event {
  Pressed(KeyCode),
  Released(KeyCode)
}

