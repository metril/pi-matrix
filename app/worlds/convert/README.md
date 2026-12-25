# JS worlds to Rust

Turns each mockup (`../mockups/worlds/*.js`, plus its style file in `../mockups/styles/`) into `<id>.rs` + `<id>.bin` in the style's crate, `../styles/<style>/src/`, each a `World` of `pi-matrix-worlds-kit`. The output is never edited by hand. The mockups are never edited either: what the converter cannot take gets a small patch.

Set up once with `(cd node && npm ci)`. Needs node 26.15.1 (the version CI pins: the tables are compressed by node's zlib), cargo and `app/lw-ref/matrix-sim.js`.

## How it works

1. `node/bundle.mjs` joins one world with its style, applies `patches/_shared.mjs`, `patches/<id>.mjs`, `late.json` and rewrites odd syntax (`desugar.mjs`).
2. The JS loading code runs once in node. Everything at file level is saved into the `.bin` (deflate; big tables go to `src/blobs/`, named by content, so the worlds of a style share them). Only code that runs per frame becomes Rust.
3. `split.mjs` gives every reuse of a scratch variable its own variable, `infer.mjs` finds one type for everything, `emit.mjs` writes the Rust.
4. `../kit/src/rt.rs` is the JS behaviour the code needs (arrays, records, strings) and `Live<T>`, the bridge to `World`: `all_skies`, `floor_cap` (WFLOOR), events, the two random streams, building in the background when `ASYNC_INIT` is set (a plain sky meanwhile).

Maths: V8 and the crate's libm differ in the last bit, and the worlds' noise functions blow that up. So the reference frames are drawn with the same libm, compiled to `node/libm.wasm` (source `rust/mwasm`). A correct port therefore matches to the last bit: **any difference is a bug, not rounding.** `NATIVE_MATH=1` uses node's own maths.

## Commands

`node port.mjs <command> [world | style | all | fail | pass]... [--full] [--pair] [--warm] [--release]`

- `run`: convert, build, compare. `gen`, `build`, `check` are the steps.
- `check` compares frames, random draws, floor cap and events with the JS, for 36 scenes, weather changes and every event forced, and which events each event's `ok` test allows in every hour, scene, wind and playlist (forced events skip the test). `--full` is the long plan. `--pair` draws a second instance in between, which must not matter. `--warm` starts from a world built as in the background: every sky tried, state forgotten (op 9), first frame drawn ahead; the JS draws its first frame twice to match.
- `trace <world> <seed> <frame>`: the first function call that differs. Seeds and frames are in `log/<id>.check`. `B=20` shows more calls before it.
- `bench`, `table`.
- `node node/patchcheck.mjs <world>`: a patch must leave the JS picture identical. Run it after every patch.
- `node node/late.mjs <world>`: moves tables the JS works out while loading to the first frame, if that changes nothing, and records it in `late.json`. Rerun when it says it no longer fits.
- `node node/modrs.mjs` (run by `gen`): writes each style's `lib.rs` (list, names from the mockups, descriptions from `../mockups/descriptions.json`, `make`), removes unused tables.
- `bash bench/build.sh`: `pim-world-bench` for aarch64, all converted worlds in one program for the Pi (`--worst` lists the slowest frames). It first draws each world's three slowest skies, listed in `rust/all/src/heavy.txt`; after big speed changes refill that file with the output of a PC build run with `--scan`; `--texts` counts texts made while running. Do not run it together with `port.mjs`.

`PORT_TMP` (default: `pim-port` in the system temp folder) holds the builds, the test-bed workspace, `results.json` and the logs (`log/<id>.gen`, `.rustc`, `.check`). `PORT_JOBS` (3) is the number of jobs, `CARGO_BUILD_JOBS` that of cargo. `PORT_MOCKUPS` and `PORT_OUT` point the converter at other mockups and another output folder, for trials.

CI (job `worlds`, one matrix entry per style) regenerates the style, fails if the committed files differ, and runs `check <style> --warm`.

## Fixing a failing world

- **conflict** (`C` in `log/<id>.gen`, `a~b | why | code`): one place holds two kinds of value. Split the variable, use a second field, or `null` instead of `0`/`''`, in `patches/<id>.mjs`.
- **problem** (indented line in the same log): syntax or a function `emit.mjs` does not know. "a number that may also be a list": an argument is sometimes a number, test it with `typeof` in the patch (see `icecave`). Otherwise teach it, or write the JS in a plainer way in the patch.
- **N note**: a lookup by a computed key (`S[k]`) leaves out fields of another type. Harmless unless the code really reaches them; then the world stops with "read of undefined". Give those fields names of their own.
- **RUSTC**: `log/<id>.rustc`. Nearly always a converter bug.
- **PANIC** "read of undefined": as for the note, or a list index past the end.
- **FAIL**: `trace`. The first differing call names the function; the arguments show which value went wrong.

- **Texts are never freed.** A text key built from changing numbers (`id += a + ';'`) leaks memory and costs time. `check` prints `texts`, the bench's `--texts` shows whether they keep growing; compare numbers instead (see `_shared`, `maplegorge`).
- **FAIL only with `--warm`**: something at file level still remembers the frames drawn ahead. Clear it in `FRESH9 = function () {...}` in the patch (see `seaofclouds`).

A patch is a list of `[text or regex, replacement]`; each must match exactly once.

```js
export default [['q = S.a || 0;', 'q = S.a ? S.a : NONE;']];
```

## Adding a style

1. Copy `styles/<style>.js` and `worlds/<style>.*.js` into `../mockups/`, and add each world's one-line description to `../mockups/descriptions.json`. `approved.txt` already lists all 80 ids.
2. New crate `../styles/<style>/Cargo.toml` (copy `cycled`, change the name).
3. `node port.mjs gen <style>`, then `node port.mjs check <style> --full --pair --warm`. Run `node node/patchcheck.mjs <world>` for patched worlds.
4. Register it: the dependency in `../Cargo.toml`, one `Style` line and one `<style>_draws_every_sky` test in `../src/world/mod.rs`.
5. `app/Cargo.toml`: `opt-level = "s"` under `profile.release.package`, `2` under `profile.dev.package`.
6. `.github/workflows/ci.yml`: add the style to the `worlds` matrix.
7. In `app/`: `cargo run --release --features sim --bin lw-sim -- thumbs`, and commit `assets/thumbs` (the picker's pictures; a test fails without them).
8. Raise the world count and the style list in `app/tests/lw.rs` (the catalog test).
9. `cargo run --bin openapi > openapi.json` is only needed if the API itself changed (the world list is not part of it).
