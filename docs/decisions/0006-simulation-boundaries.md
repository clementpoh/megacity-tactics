# 0006: Simulation boundaries

- Status: accepted
- Date: 2026-12-11

## Context

ADR 0005 chose a `sim` crate with no rendering dependencies, enforced by the compiler. That boundary holds: `sim` depends on nothing outside std and its own tests. But the audit of the prototype's first simulation code found boundaries inside `sim` that are not enforced:

- Two copies of the map. `SimState` holds a `TileGrid`, and `Battle` holds another. Nothing keeps them equal, so a battle and the campaign state can disagree about the same cell.
- Public fields bypass rules. `Unit`, `MapPart` and the turn `Entry` have all-public fields, so a caller can set hit points above a unit's limit, move a unit onto another, or change a part's value without going through `damage`.
- A test helper is public API. `Battle::set_hp` rewrites hit points and is callable from anywhere.
- Unchecked writes. `TileGrid::set` accepts any part, including a rubble cell or a part with zero hit points, so the grid can be put into a state `damage` would never produce.
- Presentation state in `sim`. `LevelView` (which level the camera shows) is in `sim` but used only by the game crate.

## Decision

1. **One owner per piece of state.** The authoritative map lives in exactly one place: `SimState.grid`. A `Battle` does not hold its own grid. Battle operations take the grid from the state that owns it.
2. **Rules are enforced by the types, not by callers.** Fields that carry a rule (hit points, positions, AP) are private. Outside code reads them through accessors and changes them only through methods that check the rule.
3. **Writes that bypass rules are not in the public API.** `TileGrid::set` is restricted to map construction (`TileGrid::build` or a builder), so a running simulation changes cells only through `damage` and the battle commands. Test helpers that break rules live behind `#[cfg(test)]` or a `testing` module that only dev-dependencies can reach.
4. **Presentation state stays out of `sim`.** `LevelView` moves to the game crate. The rule for what belongs in `sim` is: it is state or a rule that affects the outcome of a replay. Anything that only affects what is drawn is out.
5. **Replay is the only way to change a running simulation from outside.** Callers send `Command`s; they do not reach into `SimState` to change it. Read access to state stays public so renderers and tests can inspect it.

## Reasons

- Two copies of the map is a bug waiting to happen, and the battle and the campaign are meant to share it.
- Private fields with checked methods make the rules (AP never negative, hit points never above the maximum, one owner per cell) hold for every caller, not only the ones that remember them.
- Keeping rule-breaking writes out of the public API means a replay log is a complete record of how the state was reached, which the golden tests depend on.
- Moving presentation state out keeps the test suite for `sim` free of view concerns, and matches the "simulation separate from presentation" principle in AGENTS.md.

## Consequences

- Breaking changes to `sim`'s public API: `Battle` will take the grid from `SimState`, unit fields become private, `TileGrid::set` moves behind map construction, and `LevelView` moves out. Tests and the game crate are updated in the same change.
- Battle operations need the grid passed in, so `Battle` no longer owns a map. This is the main design cost; it is worth it to have one source of truth.
- The golden replay hash may change again, because the state layout changes. It must be reviewed, not accepted blindly.

## Implemented (2026-12-11)

- One map: `SimState.grid` is the only map. `Battle` no longer owns one; `Battle::apply` takes the grid by reference.
- `Unit` has private fields, a constructor and accessors. `Battle::set_hp` is removed. Scenarios that need a unit near death build it with low hit points.
- `TileGrid::set` is removed. `TileGridBuilder` places parts before a simulation starts and refuses rubble and zero-hp parts, which `damage` would never leave on the map.
- `LevelView` moved from `sim` to the game crate.
- Boundaries are tested with behaviour tests (`tests/boundaries.rs`) and with `trybuild` compile-fail cases (`tests/compile_fail/`). Each leak was planted and caught by the test meant to catch it.

Two of my own test mistakes were fixed along the way: a boundary test had a `replay` call whose result was discarded, and a fixture generated zero-hp parts that the builder now refuses.

## Amended (2026-12-11): battles change the map through `damage`

Milestone item 3 lets units attack walls and props, so `Battle::apply` now takes the grid as `&mut TileGrid` and returns the `DamageOutcome`, which `replay` adds to the collateral tally. The "by reference" note above described the code at the time, when battles only read the map.

This keeps the decision as written. Decision 1 holds: the map lives only in `SimState.grid`, and the battle borrows it and keeps no copy. Decision 3 already said a running simulation changes cells "only through `damage` and the battle commands". What is now explicit:

- A battle changes the map only through `TileGrid`'s rule-checked methods: `damage` today, and the surface tick from ADR 0010 later. It never writes cells any other way. `TileGrid` has no public raw write, so the compiler enforces this for anything outside `grid.rs`.
- One command applies all of its effects. Direct callers of `Battle::apply` (the AI, the view's `check`, tests) see the whole command, not half of one.
- A boundary test pins this: `a_battle_changes_the_map_only_through_damage` in `tests/boundaries.rs`. After any battle command, the grid must equal one `damage` call at the attacked cell, or be unchanged. Two planted leaks were caught by it: an extra write on end turn, and a part attack that dealt the wrong damage.

Clement chose this over moving the damage into `replay::step` (2026-12-11). With that alternative, direct `Battle::apply` callers would spend AP without breaking the wall, and every later environment effect would have to be passed back to `step` as a request.

## Amended (2026-12-15): events are returned from `apply`, not stored

The player-facing log and the event callouts need to know what each command caused: a hit, a miss, a kill, a breach, a witness, the press arriving. Decided 2026-12-15:

- `Battle::apply` (and `replay::apply`) return the events the command caused, as a list. The list is a value, not state: it is not stored on `SimState` and is not part of the state hash. A replay that reaches the same state gives the same events, and replay tests check the list directly.
- The sim decides what an event is and when it happens (the rules). The game decides how an event reads: the callout words, the log wording, the colour. Event wording is presentation and stays out of `sim`, by decision 4.
- A miss is an event, so a missed attack can show "Miss". Its wording is fixed now, before hit chance is tuned below 100.
- Storing events on `SimState` was rejected: it would put presentation history into the hash and the replay log, so every change to what the player sees would be a replay change.

This amendment decides the shape only. Built since, in `crates/sim/src/events.rs`.

## Not decided

- Whether `SimState` should become the only root for all of `sim` (campaign, battle, rng) or stay one struct per concern. The prototype only needs the battle and the map, so this waits.
- The exact name and form of the test-only module.
