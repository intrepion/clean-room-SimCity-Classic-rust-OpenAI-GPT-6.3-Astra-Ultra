# City sandbox on raw wgpu

Run from the project root with the [desktop prerequisites](../README.md#play-on-desktop). The first command opens a growing town on map 42. The second starts from empty land. Use any unsigned 32-bit seed.

```sh
cargo run --locked --release --manifest-path desktop/raw/Cargo.toml
cargo run --locked --release --manifest-path desktop/raw/Cargo.toml -- --seed 42
```

## Try a neighborhood

On an empty map, draw a street on the west bank. Place a power station beside it and zone homes along the opposite side. Press **Month** to watch residents arrive. Add shops and industry for jobs. Build a park beside homes to buffer factory noise. Hover over an undeveloped site to find out what's missing.

In the starter town, try extending the central road east. Place a bridge on each water tile and continue the road on the other bank. Zone homes beside that new street. Clear one bridge and inspect how the district changes at the next month. Restore it to reconnect power.

| Action | Mouse | Keyboard |
| --- | --- | --- |
| Build or clear | Select a tool, then click or drag on the map | 1 Road, 2 Power, 3 Homes, 4 Shops, 5 Industry, 6 Park, 7 Bridge, 8 Clear. Use arrows to move and Enter to apply. |
| Inspect without building | Choose Inspect and point at a lot | 9 or Escape, then arrows |
| Move the map | Right-drag, or select Pan and drag | 0 for Pan, then arrows |
| Zoom | Turn the mouse wheel over the map | + and − |
| Pause or play | Play or Pause | Space |
| Advance to the next month and pause | Month | Period |
| Cycle through 1×, 4× and 16× | Speed button | F |
| Adjust tax from 0% to 20% | Buttons beside Tax | [ and ] |
| Start again on the same empty terrain | New, then Sure | R twice |
| Save a new file | Save | S |

The three demand meters show Homes, Shops and Industry. Color to the right of the white line signals an opportunity for growth. **Net/mo** shows the last monthly result. The simulation pauses on loss of focus. Construction takes effect immediately, even while paused. Each successful site in a drag is charged separately. Clearing a lot gives no refund.

## Keep a town

Save before closing. The client prints a new path under `saves/town-<hash>.json` and refuses to replace an existing file. Copy this file to another device or import a sandbox JSON file from the browser. Replace `my-town.json` below with the actual path. The simulation, terrain and command history are portable. The view and tool selection reset on load.

```sh
cargo run --locked --release --manifest-path desktop/raw/Cargo.toml -- --town my-town.json
```

Use `--challenge` for Bellwether Cut and `--load` for its older scenario files. The reference replay remains the ferry challenge for comparisons with the other desktop clients.

```sh
cargo run --locked --release --manifest-path desktop/raw/Cargo.toml -- --challenge
cargo run --locked --release --manifest-path desktop/raw/Cargo.toml -- --load fixtures/ferry-v1.json
cargo run --locked --release --manifest-path desktop/raw/Cargo.toml -- --replay 6000
cargo test --locked --manifest-path desktop/raw/Cargo.toml
cargo test --locked --manifest-path desktop/raw/Cargo.toml --test client -- --ignored
```

The last test opens a real window and requires a graphics adapter. The raw interface uses the shared wgpu mesh and original bitmap lettering. Native screen reader integration and controller input remain outstanding.
