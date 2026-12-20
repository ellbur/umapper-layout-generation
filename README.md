# umapper-layout-generation

Compiles a [totalmapper](https://github.com/ellbur/totalmapper) layout to C for [umapper](https://github.com/ellbur/umapper), so the same layout can run in QMK keyboard firmware.

```sh
cargo run -- test-layouts/super-dvorak.json > layout-definitions.c
```

It reads the same JSON as totalmapper, including the shorthands (`row`/`letters`, `@` aliases), `absorbing` with `except_next`, `requires_fresh`, and `repeat`.

## Keeping up with totalmapper

The layout-reading code is copied from totalmapper rather than shared as a crate. Each copied file says so at the top and names the totalmapper commit it came from: `key_codes.rs`, `events.rs`, `keys.rs`, `fancy_keys.rs`, `fancy_layout_interpreting.rs`, `layout_parsing_formatting.rs`, `char_production_map.rs`, `physical_keyboard_layouts.rs` and `layout_loading.rs`. When totalmapper's schema changes, copy them again.

`test-layouts/super-dvorak.json` is totalmapper's `super-dvorak` default layout.

## Repeat

The keyboard does not send timed repeat events of its own (they are not reliable), so:

- `"Normal"`: the host auto-repeats the key as usual.
- `"Disabled"`: the key is released as soon as it is pressed, so it never repeats.
- `{"Special": ...}`: treated like `"Disabled"`. The first press is sent, as in totalmapper, but the special repeat keys are not.
