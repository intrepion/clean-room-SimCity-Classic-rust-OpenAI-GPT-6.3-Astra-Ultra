# Bellwether Cut save and replay format

See [the v1 ferry fixture](../fixtures/ferry-v1.json). Files are UTF-8 JSON. Preserve the original text through JavaScript. The seed and hash can exceed a JavaScript Number's exact range.

Version 1 stores a rules identifier, a snapshot with its seed and ordered command history, and a 64-bit state fingerprint. The snapshot is the state *after* all commands at its tick. Tick zero is before the first simulation step. For each command the engine advances to its tick, validates it against current funds and layout, then applies it. Same-tick actions follow list order. Only accepted actions enter history. A tick at the end of a shift settles the shift before accepting new commands.

At import, reject unknown versions and fields, invalid JSON, excessive sizes, invalid command order, failed purchases and mismatches between state, hash and replay. Only return a verified replacement. Never trust a claimed score from an imported file. The FNV-1a fingerprint detects regressions and provides no proof of authenticity. The native storage API uses exclusive creation and never writes to an existing save. A failed write can leave an incomplete new file. Preserve the original and choose a new destination on retry.

## V1 bounds

- Maximum input length is 4 MiB. Native reads stop after one extra byte.
- Maximum history is 65,536 accepted commands. Reject further edits with an explicit limit error.
- Maximum time is 100,000,000 ticks. Advancement stops at that boundary to ensure that all valid exported scenarios can be replayed with bounded work. This is over 115 days at 1×.
- Import re-simulates the entire history. For longer sandbox campaigns, assess checkpoint migration and loading cost before revising the bounds.

## Hash layout

Start with FNV-1a offset 0xcbf29ce484222325. XOR each byte into the accumulator, then multiply by 0x100000001b3 modulo 2^64. Encode each of these fields as eight little-endian bytes in order.

1. Rules version (1)
2. Seed
3. Simulation tick
4. Crossing (lane 0, ferry 1, causeway 2, bridge 3)
5. Extra homes (0 or 1)
6. Signed treasury in two's complement
7. Flour
8. Loaves
9. Staffed shifts
10. Challenge status (playing 0, won 1, lost 2)

The fingerprint intentionally ignores the presentation, input pacing and the path taken to an equivalent state. The fixture uses seed 42 and builds the ferry at tick 0. At tick 6000 the city has 54 coins, 44 flour, 100 loaves and 20 staffed shifts. Its fingerprint is `76fa8d44ed996bd5`.
