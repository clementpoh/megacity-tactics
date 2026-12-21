# Terrain audit, 2026-12-20

[Design guide](../README.md) · [Fitting dimensions](../fittings.md) · [Route placement](#where-actions-change-a-route) · [Scripted missions](#scripted-mission-audit) · [Visual studies](#earlier-visual-and-frame-time-studies)

The prototype seed generated 958 sections. The [catalogue check](../../../crates/sim/tests/terrain.rs) found 958 public address terminals, 466 privacy curtains, 238 sliding shelves, 236 drains and 355 retractable spans with layout 3. These are fixture counts. A section can contain several spans. The [site tests](../../../crates/sim/tests/sites.rs) check access to a neighbouring tile for every fixture, along with exits, occupants and objectives.

For all 958 sections, the six contracts give 958 × 6 = 5,748 checks with a visiting team. The checks cover stable fixture wiring between contracts and paths to objective markers. The catalogue test compares every pair of floor plans for exact duplicates, ignoring people and ownership. A unique footprint can still feel familiar.

## Where actions change a route

Layout 3 traces minimum AP paths from the entrance to the section's fixed objective areas, stairs and exits before installing devices. The same procedure runs for each contract, even when the actual evidence shifts to make room for someone. It favours narrow crossings, keeps moving spans off stair landings and favours water near drains and hydrants. Ordinary doors keep their layout 2 positions so existing shortcuts remain open to foot traffic. Locked passages favour busy routes. Wiring stays stable if the objective or squad changes. Layouts 1 and 2 retain their old generators for playback.

The [placement check](../../../crates/sim/src/grid/terrain/placement.rs) takes the first section of each area and wing. It counts the **moving tile**, not the control. A bay counts once if a shelf, hatch or bridge can close a tile on any of the reference paths.

| Sample | Layout 2 on route / installed | Layout 3 on route / installed |
| --- | --- | --- |
| 30 front sections | 11 / 41 | 49 / 60 |
| 30 service sections | 5 / 34 | 36 / 37 |
| Both | 16 / 75 | 85 / 97 |

The score measures placement against the same paths used for generation. It cannot tell us which shortcuts a player will actually use. Twelve moving tiles sit off those paths. Requiring a free adjacent control, a dry tile, a safe landing and a clear objective can limit placement. Upper decks repeat the same bridge or hatch action across floors, especially in the taller industrial buildings.

## Scripted mission audit

Run `cargo run -p sim --example section_audit` for CSV results. The [audit](../../../crates/sim/examples/section_audit.rs) uses the campaign comparison squad with normal fog, a prototype city, mission seed 17, no outside team and no pressure. It samples one address per area and wing across six contracts. Scoring stops after 30 rounds or 1,000 orders. On timeout the script checks the replay and logs a separate continuation up to 60 rounds or 2,000 orders.

| Contract | Squad wins out of 60 | Reached the limit |
| --- | --- | --- |
| Combat | 60 | 0 |
| Rescue | 60 | 0 |
| Investigation | 60 | 0 |
| Containment | 60 | 0 |
| Infiltration | 58 | 2 |
| Evacuation | 60 | 0 |

Layout 2 and layout 3 gave identical outcomes in these 360 trials. All 360 layout 2 starting hashes were reproduced with the compatibility path. With the updated campaign comparison squad, two service infiltrations exceeded the scoring limit. Assembly finished in the continuation. At the scoring limit the Nave scout had yet to discover a return path to the west exit. It did not finish during the continuation. With full map knowledge, the [scripted traversal test](../../../crates/game/tests/section_runs.rs) finished Assembly and Nave in 12 rounds each and Beds in 15. All three command logs replayed correctly.

The script completes 358 of 360 cases without deliberately operating the new devices. That makes them optional in this sample. It also raises a design question for human playtests. Can players see a reason to change a route, and do they notice the longer return trip in service wings? Compare travel time and collateral with and without a shortcut before tuning difficulty.

## Earlier visual and frame-time studies

See [inspection tools](../fittings.md#inspection-tools) for the capture commands.

The visual sample covers one front and one service section for each of 30 area types. At 1280 × 720, `floors` produced 164 deck views and `readability` produced 30 × 2 × 3 = 180 views with fog. The sample checks framing and cutaways across the area types. It does not cover every address or every interaction state.

Three `profile` runs sampled 5 sections × 2 views × 120 intervals × 3 runs = 3,600 intervals. Taking the middle of the three medians for each view gave 7.62–11.68 ms across the ten views. Pump Street at deployment had 95th percentiles of 7.65, 111.79 and 9.35 ms. A fourth run after the workspace checks added 1,200 intervals. Pump Street at deployment measured 16.96 ms at the 95th percentile, and all ten views measured 16.96–17.52 ms at that percentile. The earlier spike did not recur. The change in pacing between runs makes these observations unsuitable for a frame-rate guarantee.
