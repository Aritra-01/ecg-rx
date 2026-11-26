# Rust migration plan: ECG-RX (TypeScript/JavaScript)

1 package, 2 source files (398 lines), 0 test files, 0 UI files, grouped into 2 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 2 | 0 | 0 | 0 |

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `model/` | 313 | 61 | 81 | 0 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (2); Number semantics (12) |

### `model/`

313 lines in 1 file, wave 0, priority 61, readiness 81, bridge **napi-rs**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- String offsets and slicing x1: `model/ecg-core.mjs:309`
- Insertion-ordered maps and object keys x2: `model/ecg-core.mjs:147`, `model/ecg-core.mjs:161`
- Number semantics x12: `model/ecg-core.mjs:210`, `model/ecg-core.mjs:261`
- Exceptions x2: `model/ecg-core.mjs:294`, `model/ecg-core.mjs:323`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. ECG-RX (`.`, node, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `tools/` | ready | 85 | 83 | napi-rs | String offsets and slicing (4); Regex features the `regex` crate lacks (1) |
| 0 | `model/` | ready | 313 | 81 | napi-rs | String offsets and slicing (1); Insertion-ordered maps and object keys (2) |

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Insertion-ordered maps and object keys** (Medium): JS Map, Set and object keys keep insertion order. `HashMap` does not: use `indexmap` wherever order reaches output. With serde_json's `preserve_order`, `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. Sort with `js::sort` when a comparator can return NaN: the order then depends on V8's algorithm.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.

## Whole app

Shape: **library**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| ECG-RX: `.` | library | no main and no server: the package's public API |

### Every dependency

None.

### Pieces, in port order

- wave 0: `model/` (313 lines)
- wave 0: `tools/` (85 lines)

### Decisions for the user

**D1** (shape): The app is a library, entered through ECG-RX (.). Port every entry point, in that shape?

> Yes: the Rust crate's public API becomes the library's front door

