# Cutover — from the JS site to the Rust site

Run once, when parity is green. Everything here is on `main`; the work happened on
`rust-port` (ADR-007).

## 0. Preconditions

- [ ] `node rust/build.mjs` succeeds and `rust/site/` is current.
- [ ] `node rust/parity.mjs port --root rust/site` reports `console: clean`.
- [ ] Every state in `rust/parity.mjs compare` is identical or its difference is written down in
      `rust/port/PARITY.md` and accepted.
- [ ] `rust-anything gate rust/model-rs` and `rust-anything gate rust/murmur-rs` both pass.
- [ ] `git status` on `rust-port` is clean apart from the files this cutover adds.

## 1. Tag what is being replaced

```bash
git checkout main
git tag -a pre-rust-port -m "The vanilla-JS ECG RX site, before the Rust rewrite"
```

The tag is the promise that the original is always one `git checkout pre-rust-port` away, which is
what "kept in git history" means in ADR-007.

## 2. Bring the port onto main

```bash
git merge --no-ff rust-port -m "Rewrite ECG RX in Rust"
```

## 3. Put the built site at the repository root

GitHub Pages serves this repository's `main` root, so the root *is* the deploy:

```bash
cp rust/site/index.html rust/site/index.css rust/site/favicon.svg .
cp rust/site/heart-murmur-lab.html rust/site/heart-murmur-lab.css .
rm -rf pkg assets && cp -r rust/site/pkg rust/site/assets .
```

The two HTML files keep their names, so the old URLs keep working; what changes is that they now
contain 7 KB of markup and one module import instead of 63 KB of markup plus 46 KB of inline script.

## 4. Retire the inline-JS originals

Their content no longer exists in the tree — the built files replaced them — and the `pre-rust-port`
tag holds the originals. Remove anything that only made sense for them:

```bash
git rm -r --cached --ignore-unmatch qa >/dev/null   # only if qa/ is not shipped; it is test evidence, keep the files
```

Keep `qa/` (harness + captures) and `rust/baseline/` (parity evidence): they are what lets the next
person re-verify the port.

## 5. Commit and push

```bash
git add -A
git commit -m "Serve the Rust rewrite from main

- Rust WASM app replaces both inline-JS labs; 100% of the JavaScript is now Rust
- model-rs and murmur-rs are gate-green against 915 and 4111 recorded cases
- built site at the repository root for GitHub Pages
- originals preserved at tag pre-rust-port"
git push origin main --tags
```

## 6. Verify the deploy, not just the push

```bash
# Pages build takes ~1 minute after the push
curl -sSI https://aritra-01.github.io/ecg-rx/ | head -1
curl -sS https://aritra-01.github.io/ecg-rx/ | grep -c 'pkg/ecg_rx_app.js'   # expect 1
curl -sSI https://aritra-01.github.io/ecg-rx/pkg/ecg_rx_app_bg.wasm | head -1 # expect 200 + application/wasm
```

Then load both pages in a headless browser against the live URL with the same harness the baseline
used, and confirm the captures match `rust/baseline/`:

```bash
node rust/parity.mjs compare   # local site vs baseline
```

A deploy is done when the live URL renders without console errors, not when the push exits 0.

## 7. If it must be undone

```bash
git reset --hard pre-rust-port && git push --force-with-lease origin main
```

Pages redeploys the original within a minute. Nothing outside this repository was touched, so this
is a complete rollback.
