# Decisions — ECG RX → Rust

One ADR per decision, numbered in order, never renumbered. A changed decision gets a new
ADR that supersedes the old one.

## ADR-001: Shape — Rust core plus a Rust WASM UI, one static site

Status: accepted (2026-11-26)

Context: The app is two HTML pages with ~85 KB of inline vanilla JS (59 functions) driven by a
2D canvas, DOM controls and WebAudio. It ships with no build step and is served by GitHub Pages.

Decision: The signal model becomes a Rust crate compiled to WebAssembly; the application logic
(DOM wiring, canvas rendering, audio, event handling) is rewritten in Rust with
`wasm-bindgen` + `web-sys`; the site remains a static bundle deployable to GitHub Pages.

Consequences: No server, no JS application code, one `dist/` to publish. Anything the browser
exposes only to JS (autoplay policy, `AudioContext` resume) is reached through `web-sys`.

## ADR-002: Framework — `wasm-bindgen` + `web-sys`, not Dioxus or Leptos

Status: accepted (2026-11-26) — narrows ADR-001

Context: The original paints its own canvases and manipulates a fixed DOM by id. Its visuals are
the product: `qa/*.png` are the acceptance baseline. A virtual-DOM framework would have to
re-create the same markup and the same draw calls through an extra layer.

Decision: Build the app half on `wasm-bindgen` + `web-sys` directly: the same canvas 2D calls,
the same element updates, the same event handlers, written in Rust.

Consequences: Draw code ports line-for-line, so pixel parity is measurable rather than hoped for.
Static markup and CSS remain assets (ADR-003). No framework upgrade path, which this app does not
need.

## ADR-003: The DOM markup and CSS stay assets; all logic is Rust

Status: accepted (2026-11-26)

Context: `index.html` (63 KB) and `heart-murmur-lab.html` (60 KB) mix markup, a `<style>` block
and the inline script. Only the script is JavaScript logic. The CSS defines the clinical look
that the screenshots pin.

Decision: Split each page into `site/<page>.html` (markup), `site/<page>.css` (styles copied
verbatim from the `<style>` block) and the Rust application. The page loads the wasm module and
nothing else. No `<script>` carries application logic.

Consequences: The port covers 100 % of the JavaScript. CSS is not rewritten, so the design cannot
drift. A reviewer can diff markup and CSS against the originals mechanically.

## ADR-004: Numeric equivalence — exact where f64 allows, 1e-12 where libm differs

Status: accepted (2026-11-26)

Context: The signal model is `exp`/`sin`/`cos`/`sqrt` over f64. V8 and Rust's libm may differ in
the last unit in the last place; the rest of the arithmetic is the same operations in the same
order.

Decision: Record with `--float-tolerance 1e-12`. Never widen it to hide a mismatch. Integers,
strings, key presence and throw-vs-no-throw must match exactly.

Consequences: A port that reorders operations or drops a truthiness check shows up as a real
mismatch, not as float noise.

## ADR-005: Visual equivalence is measured against the recorded screenshots

Status: accepted (2026-11-26)

Context: `qa/` already holds desktop and mobile captures (`ecg-rx-*.png`, `murmur-*.png`) plus a
CDP harness (`verify.mjs`, `interact.mjs`, `ecg-frames.mjs`, `deeplink.mjs`) that drives headless
Chrome with no extra dependencies.

Decision: Before anything is replaced, capture a fresh baseline of both pages from the original.
After the port, capture the same states from the Rust build with the same scripts and compare.
A state that differs visually is a bug, not a redesign.

Consequences: Parity is evidence, not judgement. The original must be captured before main is
replaced — it is the only chance.

## ADR-006: The murmur lab's audio is synthesized in Rust through `web-sys`

Status: accepted (2026-11-26)

Context: The murmur page builds its sounds with `AudioContext` nodes (noise buffers, envelopes,
scheduled oscillators) inside its inline script.

Decision: Port the scheduling and envelope maths to Rust and drive `AudioContext` through
`web-sys`. Keep the existing user-gesture unlock behaviour: no sound before a click.

Consequences: The audio path is part of the port and stays testable through the same
`AudioParam` values, with no JS audio shim.

## ADR-007: Publish by replacing main's site, original kept in git history

Status: accepted (2026-11-26, user's choice)

Context: The user asked for the Rust rewrite to be pushed "alongside" and chose this option when
asked what that means: the Rust site becomes the site, the JS original survives in history.

Decision: Work on branch `rust-port`. At the end, `main` carries the Rust app, its `rust/`
workspace, the tooling and the parity evidence; the original two pages leave the tree but remain
reachable in history (tagged before removal).

Consequences: GitHub Pages serves the Rust app from main. The last pre-port commit is tagged so the
original can always be restored or diffed.

## ADR-008: Toolchain — prebuilt `rust-anything` and `wasm-bindgen`, GNU linker patched locally

Status: accepted (2026-11-26)

Context: This machine has the GNU Rust toolchain with no MinGW and no MSVC build tools. Compiling
either tool from source fails (missing `dlltool`/CRT paths); the published npm package and the
official `wasm-bindgen` release ship prebuilt Windows binaries that work.

Decision: Install `rust-anything` from npm (`rust-anything 5.0.1`) and `wasm-bindgen 0.2.130`
from its release archive; pin the GNU linker's library search path in `.cargo/config.toml` so
native test binaries link. Never `cargo install` these two on this machine.

Consequences: No multi-hour native builds, and no dependency on MSVC. The `.cargo/config.toml` line
is machine-specific and documented as such.
