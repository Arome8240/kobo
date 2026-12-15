# Kobo

A simple banking app in [Nilk](../kiln): the six screens from
`kobo-handoff/` (Home, Send money, Transfer sent, Activity, Cards,
Profile). All names, amounts and account numbers are sample data.

```sh
cargo test                                   # on Nilk's mock backend
cargo run --manifest-path ../kiln/Cargo.toml -p cargo-nilk -- nilk run android --app .
```

It depends on the Nilk checkout next to it (`../kiln`), on a branch with
app fonts and `TextField` styling (`fonts-and-field-style`).

## Layout

| | |
|---|---|
| `src/theme.rs` | The handoff's tokens: colors, type, radii |
| `src/ui.rs` | Shared pieces: icons, buttons, the switch, the tab bar |
| `src/money.rs` | The number pad's rules and the amount's formatting |
| `src/data.rs` | Sample data, and Activity's filter and day grouping |
| `src/screens/` | One file per screen |
| `tests/app.rs` | Navigation and the interactive bits, on the mock backend |

## Assets

- `assets/fonts/`: Inter (400-700) and Space Grotesk (500-700), both under
  the SIL Open Font License (the `*-OFL.txt` files). Space Grotesk ships no
  static SemiBold, so `SpaceGrotesk-SemiBold.ttf` is the variable font's
  600 instance. Nilk finds the fonts by their family name.
- `assets/icons/`: the handoff's SVG icons (`design/icons/`) rendered to
  PNG, which the app tints. After changing an SVG, run `scripts/icons.sh`
  (needs `cargo install resvg`).
