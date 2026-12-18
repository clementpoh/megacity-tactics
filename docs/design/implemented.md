# Implemented rules

A checklist of the rules in the decision records, and whether the code and tests build them. It is not a decision record: it adds no rules, and a row changes only when the code or its tests change.

Each row names a rule by a stable ID (`ADR.section`, or `ADR.bullet` where the ADR does not number its rules), the status, and the test that proves it. `scripts/check.sh` fails if a "Built" row names a test that does not exist in the sources. That keeps the table honest about tests, not about whether a test checks the right thing: that still needs review.

Status: **Built** (code and a test that exercises it), **Partly** (some of the rule is built), **Not built** (design only).

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0023.1 | Hit chance from accuracy, range, cover, watch and height, kept 5..=95 | Built | `ranged.rs` `hit_chance` | `the_adr_worked_examples_match_exactly` | 2026-12-18 |
| 0023.2 | Cover is the best part on the shooter's side, read from the grid | Built | `ranged.rs` `cover_against` | `cover_is_the_wall_on_the_shooters_side_not_the_far_side` | 2026-12-18 |
| 0023.2b | Height does not cancel cover | Built | `ranged.rs` `cover_source` | `height_does_not_cancel_cover` | 2026-12-18 |
| 0023.3 | A miss goes somewhere: strays into cover, or along the line | Not built | none | none | 2026-12-18 |
| 0023.4 | Shooting a wall or prop always hits | Not built | `battle.rs` `attack_part` exists, no test pins the always-hit rule | none | 2026-12-18 |
| 0023.5 | Watch: pay now, fire at the first enemy that enters the arc | Not built | none (`watch` is only a hit-chance term) | none | 2026-12-18 |
| 0023.6 | One gunfire scrutiny point per round, however many shots | Not built | `ranged.rs` `GUNFIRE_ROUND` (unused) | none | 2026-12-18 |
| 0023.6b | Gunfire makes no witness | Built | `battle.rs` horror notice | `ordinary_gunfire_makes_no_witness` | 2026-12-18 |
| 0023.7 | Prototype weapons (carbine, pistol) | Built | `ranged.rs` `CARBINE` | `weapon_is_a_plain_value` | 2026-12-18 |
| 0019.facing | Front arc of five directions drives sight | Built | `fog.rs` `sees_from_facing` | `a_facing_unit_sees_its_front_and_not_its_back` | 2026-12-18 |
| 0019.turn | Turning costs half an AP | Built | `battle.rs` `TURN_UNITS` | `turning_costs_half_an_ap` in `tests/facing.rs` | 2026-12-18 |
| 0025.1 | Violence and noise make civilians afraid | Partly | `civilians.rs` `Fleeing` | `gunfire_alone_does_not_make_civilians_flee` | 2026-12-18 |
| 0022.escalate | Creatures escalate by kind (built); humans escalate by gear (not built) | Partly | `battle.rs` `UnitKind` covers the kind half; no human gear exists | `a_window_that_witnesses_turns_into_an_enemy_at_the_end_of_the_round` | 2026-12-18 |
| 0022.sources | Enemy gear from issue, the black market and horror kit | Not built | none | none | 2026-12-18 |
| 0022.verbs | Each gear step adds a verb, not a damage tier | Not built | none | none | 2026-12-18 |
| 0022.procure | Agency gear by licence, trade or capture, each with its cost | Not built | none | none | 2026-12-18 |
| 0024.1 | Six slots, no weight, no swapping: main weapon, secondary, armour, two belt, backpack | Partly | `battle.rs` `Unit::weapon` (main weapon only) | `weapon_is_a_plain_value` | 2026-12-18 |
| 0024.1b | The secondary slot holds a sidearm or a melee weapon, not both | Not built | none | none | 2026-12-18 |
| 0024.2 | Ablative armour: armour points soak damage before HP | Not built | none | none | 2026-12-18 |
| 0024.3 | Belt items are used up; throws land exactly; charges go off next turn | Not built | none | none | 2026-12-18 |
| 0024.4 | Magazines for every gun in the main game; none in the prototype | Not built | none (prototype has no ammunition, as intended) | none | 2026-12-18 |
| 0024.5 | Dropped gear can be picked up for 1 AP | Not built | none | none | 2026-12-18 |
| 0024.6 | Armoury with provenance; loadouts refill from stock | Not built | none | none | 2026-12-18 |
| 0024.7 | Recovery depends on holding the field | Not built | none | none | 2026-12-18 |
| 0024.8 | Prototype set: carbine, pistol, knife, unarmed strike, vest, canister, charge | Partly | `ranged.rs` `CARBINE`; melee constants in `battle.rs` | `weapon_is_a_plain_value`, `a_diagonal_attack_lands_and_keeps_its_whole_ap_cost` | 2026-12-18 |
| 0025.3 | Being afraid makes civilians flee and panic spreads | Not built | none | none | 2026-12-18 |

Note on 0025.1: the table marks it Partly because fleeing exists, but the test named proves only that gunfire alone does not make civilians flee, not that violence does. That is the part not yet built.
