# Development guide

Umran has a Rust simulation engine and a browser workbench. All linguistic
logic runs in Rust. The front end presents the engine's results, and there
is no backend.

## Run locally

Install [mise](https://mise.jdx.dev/) and run these commands from the checkout:

```sh
mise trust
mise install
mise run dev
```

Mise reads the Rust version, components, and WASM target from
`rust-toolchain.toml` and installs them through rustup. `mise.toml` pins
Bun, Node, Vale, and the `wasm-bindgen` CLI. When updating `wasm-bindgen`
in `Cargo.lock`, update its CLI pin in `mise.toml` too. The development
task installs the front-end dependencies from the Bun lockfile.

This builds the WebAssembly bindings and serves the workbench at
`http://127.0.0.1:5173/`. Generated bindings live in `web/src/wasm` and are
ignored in Git.

## Build and check

GitHub Actions runs the same tasks as local development:

```sh
mise run build    # WASM, TypeScript check, and a static site in dist/
mise run check    # Rust format, Clippy, and tests, then the build and web tests
mise run prose    # install the Vale rules, test them, and lint the prose
mise run parity   # compare the same replay in native Rust and WASM
```

Run `mise tasks` to list the available tasks. To run an individual command
with the pinned tools, use `mise exec --`. For example,
`mise exec -- bun run check` checks TypeScript without rebuilding WASM.
The browser tests import the generated bindings, so build them first if
you run the tests separately.

[Prose and linting](prose.md) describes the rules, audit findings, and
coverage limits.

## Commit style

Write a short, plain-English imperative subject with no type prefix or
trailing period, such as “Trace a borrowed word to its source”. Keep one
logical change per commit. If the reason is not clear from the subject,
leave a blank line and explain why in the body. Wrap prose at 72 columns.

## Test offline support

Run `mise run build`, then `mise exec -- bun run preview` and open
`http://127.0.0.1:4173/`. Offline support is enabled only in production
builds. Deployment requires HTTPS, with localhost also supported.

The manifest, icons, and service worker support subpaths such as `/umran/`.
Fonts fetched while the worker is active are cached too. Fonts not yet
cached fall back to local serif faces when offline.

For installation, saved worlds, and update behaviour, see
[offline use and saving](guide.md#offline-use-and-saving).

## Architecture

- **Rust engine (`crates/umran-sim`).** Holds all the linguistics, has no
  knowledge of the browser, and is tested natively.
- **WebAssembly facade (`crates/umran-web`).** Uses `wasm-bindgen` to keep
  the history and serve ready-to-show JSON views to the browser.
- **React and TypeScript front end (`web/`).** Built with Vite. It handles
  presentation and never makes or changes a word. Worlds run in an engine
  worker so simulation does not block the page.

### Deterministic histories

Every random draw comes from a ChaCha8 stream keyed by its purpose.
Adding a new process leaves existing streams' draws unchanged. The same
seed gives the same history natively and in WebAssembly.

A saved world is a seed plus the actions taken. Past years are recovered
by replaying, with cached checkpoints. The [history guide](history.md)
covers exact reading points, branching, save revisions, and recovery.

### Linguistic evidence

The comparative method reconstructs relationships without reading the
true family tree. Its results are evaluated against that record
separately.

Sound frequencies come from [PHOIBLE](https://phoible.org/), the basic
vocabulary is the Leipzig–Jakarta list, and borrowing is checked against
the [World Loanword Database](https://wold.clld.org/). Statistical tests
check behaviour in bands over many seeds rather than exact outputs.

The [engine model](engine.md) describes the implementation and calibration
module by module. Its [command-line examples](engine.md#studying-one-mechanism)
study individual mechanisms, such as word erosion or family divergence.
The [product frame](book.md) describes the book, four screens, and the
found → run → read → revise loop.

## Project layout

```text
crates/umran-sim   the engine: world, map, sounds, words, names, history
crates/umran-web   the WebAssembly facade and its JSON views
web/src           the React workbench and engine worker
scripts/          parity checks, prose linting, and font tooling
tests/            browser-side unit and rendering tests
docs/             user guides, engine model, product frame, and save format
brand/            the astrolabe mark and logo generator
AGENTS.md         architecture notes and rules every change keeps
```

Edit `brand/build.js` and run `mise exec -- bun run brand` to redraw the
icons and logos.
[AGENTS.md](../AGENTS.md) records the engine invariants and component map.
