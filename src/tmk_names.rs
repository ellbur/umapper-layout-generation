
use crate::key_codes::KeyCode;
use KeyCode::*;

pub fn keys() -> Vec<Option<KeyCode>> {
  vec![
    None,
    None,
    None,
    None,
    // 4
    Some(A),
    Some(B),
    Some(C),
    Some(D),
    Some(E),
    Some(F),
    Some(G),
    Some(H),
    Some(I),
    Some(J),
    Some(K),
    Some(L),
    Some(M),
    Some(N),
    Some(O),
    Some(P),
    Some(Q),
    Some(R),
    Some(S),
    Some(T),
    Some(U),
    Some(V),
    Some(W),
    Some(X),
    Some(Y),
    Some(Z),
    // 0x1E
    Some(K1),
    Some(K2),
    Some(K3),
    Some(K4),
    Some(K5),
    Some(K6),
    Some(K7),
    Some(K8),
    Some(K9),
    Some(K0),
    // 0x28
    Some(ENTER),
    Some(ESC),
    Some(BACKSPACE),
    Some(TAB),
    Some(SPACE),
    Some(MINUS),
    Some(EQUAL),
    Some(LEFTBRACE),
    Some(RIGHTBRACE),
    Some(BACKSLASH),
    // 0x32
    None,
    Some(SEMICOLON),
    Some(APOSTROPHE),
    Some(GRAVE),
    Some(COMMA),
    Some(DOT),
    Some(SLASH),
    Some(CAPSLOCK),
    // 0x3A
    Some(F1),
    Some(F2),
    Some(F3),
    Some(F4),
    Some(F5),
    Some(F6),
    Some(F7),
    Some(F8),
    Some(F9),
    Some(F10),
    Some(F11),
    Some(F12),
    // 0x46
    Some(PRINT),
    Some(SCROLLLOCK),
    Some(PAUSE),
    Some(INSERT),
    Some(HOME),
    Some(PAGEUP),
    Some(DELETE),
    Some(END),
    Some(PAGEDOWN),
    // 0x4F
    Some(RIGHT),
    Some(LEFT),
    Some(DOWN),
    Some(UP),
    // 0x53
    Some(NUMLOCK),
    Some(KPSLASH),
    Some(KPASTERISK),
    Some(KPMINUS),
    Some(KPPLUS),
    Some(KPENTER),
    // 0x59
    Some(KP1),
    Some(KP2),
    Some(KP3),
    Some(KP4),
    Some(KP5),
    Some(KP6),
    Some(KP7),
    Some(KP8),
    Some(KP9),
    Some(KP0),
    // 0x63
    Some(KPDOT),
    None,
    Some(APPSELECT),
    Some(POWER),
    Some(KPEQUAL),
    //Some(),
    //Some(),
  ]
}

pub fn key_names(k: &KeyCode) -> String {
  (match k {
    A => "",
    _ => "(missing)"
  }).to_string()
}

// vim: shiftwidth=2

