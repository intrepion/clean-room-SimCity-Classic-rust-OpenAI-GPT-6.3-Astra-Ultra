# Ebbstreet in a browser

Run the commands from a checkout with Rustup, Node 26.15.1 LTS and its bundled npm 11.21.3. The root toolchain file pins Rust and installs the browser target. Cargo and npm each have a lockfile under `web/`.

```sh
cd web
cargo install wasm-bindgen-cli --locked --version 0.2.130
npm ci
npm run build
npm run preview -- --host 127.0.0.1
```

Open the printed address. For development use `npm run dev`. Run `npm run wasm` again after editing Rust. Astro watches front-end files. The production build includes the service worker. Clear a stale local worker in your browser's developer tools when switching from preview to development on the same origin.

## Build a city

Open the project root to continue developing a [starter town](town-rules.md), or choose **New city** and enter a seed to start with an empty 128 × 128 map. Maps always start paused. The arrow next to Play advances to the next month. Speed controls offer 1×, 4× and 16×. Use **Inspect** to follow a lot as it develops. Yellow lightning indicates missing power. Drag over the map with a tool to build continuous streets or zone several lots. A failed edit leaves the site and funds unchanged. A drag applies each valid tile independently.

Use the wheel or + and − to change scale. Move with **Pan**, right-drag or Shift and the arrow keys. The marker button returns to the initial view. The number on each tool selects it from the keyboard. Use arrows to move the cursor and Enter to act. Escape selects Inspect. Space toggles play with focus on the map.

The **Bellwether Cut** link below the map opens the challenge. Its lighthouse links back to the sandbox. Switching modes preserves a local copy of changed progress. The two modes have independent save lists. The challenge continues to use its original save keys. Open the matching mode before importing. A sandbox export also works with the raw desktop client's `--town` flag and the headless `town` command. Both maps need WebGPU or WebGL2 for graphics. A browser without either can still export stored cities.

## Play Bellwether Cut

The chart starts paused. Select a project under **Harbor works** to see the proposed map and forecast. **Build** buys it. **Cancel** or Escape discards the preview. Advancing time dismisses unbuilt plans. **Play** runs at the selected speed. Space toggles the clock when focus is outside a control. **Step** advances one tick. **Next tide** completes the current shift. Hiding the tab pauses time. The book button explains production, transport and victory conditions.

Select the **Bakery** or **Homes** label on the map, or tap the bakery itself, to trace the route at high tide. The X marks the point where the flooded lane cuts off western homes. A project preview changes the route and worker forecast before any coins are spent. Select a label again or press Escape to leave this view. Accelerated play pauses at exactly tick 6000 even if a single frame would have passed the deadline.

A simple successful run uses the ferry from tick zero. Advance twenty tides. The **Saves** panel should report tick 6000 and hash `76fa8d44ed996bd5`, the same fixture checked in the native engine tests. Play can continue after the result.

## Offline use and progress

Serve the production build over HTTPS or localhost. On the first visit, stay online while the worker installs the content-addressed cache. It includes the page, manifest, scripts, styles, fonts, icons and Wasm under this site's scope. Reopen the same URL offline. A new release takes over once existing tabs close. The build has no remote asset requests, game server, analytics or account requirement.

Use **Saves → Save a copy** before leaving. Local saves are manual, keyed by site path and random ID, and remain independent of cached assets. Loading, importing and restarting preserve changed progress as a new local copy. A storage failure blocks switching away from unsaved progress. Export downloads the engine JSON including the command history. Import checks a 4 MiB bound, validates the format and replays commands before accepting the city. A hash is a regression check, not authentication. Export before clearing site data, changing origins or relying on private browsing. Browsers may evict both caches and saves.

## Subpaths, tests and deployment

The default base is `/`. For a GitHub project site set the base once before both build and tests. Use a trailing slash. Publish only `web/dist/`.

```sh
export BASE_PATH=/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/
npm run build
cargo fmt --check
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
npm audit
npx playwright install chromium
npm test
```

In PowerShell use `$env:BASE_PATH = '/clean-room-SimCity-Classic-rust-OpenAI-GPT-6.3-Astra-Ultra/'`. Linux CI can use `npx playwright install --with-deps chromium`. To reuse system Chromium set `CHROMIUM_PATH` to its executable instead. Playwright starts a loopback server on port 4328. Tests cover subpath loading, offline play, paused and accelerated time, the WebGL2 fallback, construction preview, a complete ferry challenge, the native state fingerprint, save branching, import rejection, portable export, the guide and narrow layouts.

The web host delegates all game decisions to the Rust engine. The shared raw wgpu renderer draws to one canvas. Browser controls, storage, layout and accessibility live in Astro and TypeScript. The renderer requests WebGPU with WebGL2 compatibility. A missing GPU leaves the planning controls available. Browser tests using software rasterization give no evidence for hardware frame rates, real touch devices or screen readers. A first visit needs working WebAssembly, JavaScript and network access. Opening the HTML directly from disk is unsupported.

## Reproducibility and provenance

Versions were checked against the [Node release index](https://nodejs.org/dist/index.json), [Astro npm registry](https://registry.npmjs.org/astro/latest), [Playwright registry](https://registry.npmjs.org/@playwright%2ftest/latest), [TypeScript registry](https://registry.npmjs.org/typescript/latest) and [wasm-bindgen on crates.io](https://crates.io/crates/wasm-bindgen) on 18 December 2026 UTC. The CLI and library must share version 0.2.130. The CLI build emitted future compatibility warnings in upstream buf_redux and multipart. They belong to the build tool, outside the delivered browser bundle.

The dependency manifests pin direct versions. npm audit flagged the parser in Astro's build-time SVG tools. An override upgrades css-what to 8.1.0 pending an upstream svgo update. Recheck the override when upgrading Astro. Inspect package licenses with `npm query '*'` and `cargo metadata --locked --format-version 1`.

The lighthouse, cursor labels, compass, project illustrations and interface icons are original project artwork. The UI uses locally bundled Latin weights of [Fraunces](https://www.npmjs.com/package/@fontsource-variable/fraunces) and [DM Sans](https://www.npmjs.com/package/@fontsource-variable/dm-sans) under the SIL Open Font License 1.1. Each release contains the corresponding license text. No third-party game assets are used.
