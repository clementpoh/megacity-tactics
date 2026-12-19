# Implemented rules

A checklist of the rules in the decision records, and whether the code and tests build them. It is not a decision record: it adds no rules, and a row changes only when the code or its tests change.

Each row names a rule by a stable ID (`ADR.section`, or `ADR.bullet` where the ADR does not number its rules), the status, and the test that proves it. `scripts/check.sh` fails if a "Built" row names a test that does not exist in the sources. That keeps the table honest about tests, not about whether a test checks the right thing: that still needs review.

Status: **Built** (code and a test that exercises it), **Partly** (some of the rule is built), **Not built** (design only).

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0034.layout | Reject incompatible journals before writing | Built | `saves.rs` | `incompatible_layout_stops_campaign_restore_before_autosave` | 2026-12-19 |
| 0034.clues | Entrance objects and objective details | Built | `traces.rs` | `each_study_has_a_desk_and_a_second_trace_at_the_dispatch_site` | 2026-12-19 |
| 0034.work | Respond to available controls and property damage | Built | `factions.rs` | `engineers_use_a_working_console_and_auditors_redirect_to_rubble` | 2026-12-19 |
| 0034.teams | Visitors react to evacuation orders | Built | `factions.rs` | `outside_crews_choose_work_and_respect_player_evacuation_orders` | 2026-12-19 |
| 0034.vent | Steam obscures sight until it expires | Built | `grid/fixtures.rs` | `vent_uses_normal_steam_sight_and_expiry_and_breaks_with_its_prop` | 2026-12-19 |
| 0034.lift | Check landing occupancy and action points | Built | `battle.rs` | `lift_checks_both_ends_and_charges_only_for_success` | 2026-12-19 |
| 0034.shutter | Local or remote opening without damage | Built | `grid/fixtures.rs` | `shutter_or_console_opens_same_passage_without_collateral` | 2026-12-19 |
| 0034.vertical | Cross floors from the current stair or lift | Built | `battle_view.rs` | `crossing_unseen_stairs_and_lifts_follows_the_agent_both_ways` | 2026-12-19 |
| 0034.focus | Objective focus switches floors without revealing terrain | Built | `battle_view/hud.rs` | `objective_focus_cycles_levels_without_revealing_terrain` | 2026-12-19 |
| 0034.runs | Five complete scripted runs and idle controls replay exactly | Built | `section_runs.rs` | `five_complete_dispatches_replay_through_their_outcomes` | 2026-12-19 |
| 0034.routes | Five circulation plans with distinct entries, decks, patrols and evidence, stable on revisit | Built | `venues.rs`, `objectives.rs` | `five_sections_have_distinct_entrances_upper_routes_and_evidence_pairs` | 2026-12-19 |
| 0034.playtest | Launch and replay five standalone cases outside the campaign | Built | `playtest.rs` | `standalone_sections_launch_and_replay_without_a_campaign` | 2026-12-19 |
| 0034.dispatch | Crews have agendas, limited availability and political effects | Built | `factions.rs` | `outside_crews_follow_their_interests_and_act_without_dispatch` | 2026-12-19 |
| 0034.sections | Each objective has valid targets with visiting staff | Built | `venues.rs` | `every_section_can_host_each_objective_and_a_visiting_team` | 2026-12-19 |
| 0034.evidence | Two evidence sites | Built | `objectives.rs` | `investigate_two_distinct_sites_without_clearing_the_battle` | 2026-12-19 |
| 0034.seal | Two consecutive round ends | Built | `battle.rs` | `hold_requires_consecutive_rounds` | 2026-12-19 |
| 0034.courier | Return to the exit after visiting the terminal | Built | `objectives.rs` | `infiltration_requires_the_courier_to_return` | 2026-12-19 |
| 0034.people | Specific rescue and group evacuation | Built | `objectives.rs` | `rescuing_the_designated_person_and_evacuating_three_are_different` | 2026-12-19 |
| 0034.save | Restore a live case, restart and debrief | Built | `saves.rs` | `reopening_restores_city_then_a_live_mission_and_a_debrief` | 2026-12-19 |
| 0034.resume | Finish a partially completed objective after loading | Built | `saves.rs` | `containment_can_finish_after_reopening_halfway_through_the_hold` | 2026-12-19 |
| 0033.sites | Addresses round-trip with distinct accessible layouts | Built | `sites.rs` `venues.rs` | `every_address_round_trips_and_all_mission_occupants_can_reach_an_exit` | 2026-12-19 |
| 0033.wards | Service runs, water, staff and civilian routines vary across districts | Built | `venues.rs` | `district_services_and_crowds_follow_the_address` | 2026-12-19 |
| 0033.office | One crew restores funded rooms during waits and missions | Built | `headquarters.rs` `city.rs` | `restoration_is_paid_once_and_runs_during_waits_and_missions` | 2026-12-19 |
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
| 0008.evacuate | Evacuating costs 1 AP from an adjacent squad unit; enemies cannot order it | Built | `battle.rs` evacuate; `civilians.rs` | `evacuating_costs_ap_and_needs_an_adjacent_squad_unit`, `enemies_cannot_order_an_evacuation` | 2026-12-18 |
| 0008.steps | An evacuee walks at most CIVILIAN_STEPS tiles a round toward an edge | Built | `civilians.rs` | `an_evacuee_walks_at_most_civilian_steps_tiles_a_round` | 2026-12-18 |
| 0008.route | An evacuee routes around walls and leaves from an edge tile | Built | `civilians.rs` | `an_evacuee_routes_around_a_wall`, `evacuees_walk_only_in_the_civilian_phase_and_leave_from_the_edge` | 2026-12-18 |
| 0008.witness | Only a horror makes a witness; ordinary gunfire never does | Built | `civilians.rs` | `ordinary_gunfire_makes_no_witness`, `a_civilian_who_can_see_an_enemy_becomes_a_witness` | 2026-12-18 |
| 0008.range | Witnesses see only within SIGHT_RADIUS | Built | `civilians.rs` | `an_enemy_beyond_sight_range_makes_no_witness` | 2026-12-18 |
| 0008.flee | A witness flees to the nearest exit | Built | `civilians.rs` | `a_civilian_who_sees_a_horror_flees_to_an_exit` | 2026-12-18 |
| 0008.hazard | A civilian near fire, flood or electrified water flees to an exit | Built | `civilians.rs`, `fleeing.rs` | `a_civilian_near_fire_flees_to_an_exit_and_leaves`, `fleeing_civilians_route_around_hazards` | 2026-12-18 |
| 0008.damage | Surfaces and fire do not hurt civilians yet | Built | `grid/surfaces.rs` never reads civilians | `a_civilian_near_fire_flees_to_an_exit_and_leaves` (asserts movement, not damage) | 2026-12-18 |
| 0008.civhp | Civilians have HP and can be hurt by attacks and blasts | Not built | none: civilians have no HP | none | 2026-12-18 |
| 0010.fire | Fire damages flammable parts in its cell and the four beside it, once per round | Built | `grid/surfaces.rs` | `a_gas_line_lights_its_cell_and_neighbours_and_boils_water_to_steam` | 2026-12-18 |
| 0010.water | A cut power conduit electrifies only the connected water | Built | `grid/surfaces.rs` | `a_cut_power_conduit_electrifies_the_connected_water_only` | 2026-12-18 |
| 0010.steam | Water boiled by fire becomes steam, which blocks sight | Built | `grid/surfaces.rs`, `los.rs` | `steam_blocks_sight_through_it_and_out_of_it_but_not_between_neighbours` | 2026-12-18 |
| 0010.timed | Timed surfaces run out in the environment phase | Built | `grid/surfaces.rs` | `timed_surfaces_run_out_in_the_environment_phase` | 2026-12-18 |
| 0010.oil | Oil, foam and gas leaks (the 2026-12-17 amendment) | Not built | none: proposed after the prototype | none | 2026-12-18 |
| 0013.sight | A unit sees cells in line of sight within SIGHT_RADIUS on one level | Built | `fog.rs` `sees` | `a_unit_sees_an_open_cell_within_the_radius_and_not_beyond` | 2026-12-18 |
| 0013.walls | A wall blocks sight to what is behind it | Built | `los.rs` `has_line_of_sight` | `a_wall_blocks_sight_to_what_is_behind_it` | 2026-12-18 |
| 0013.squad | The squad's view is the union of its units' sight | Built | `fog.rs` `squad_view` | `an_enemy_out_of_sight_is_not_in_the_squad_view` | 2026-12-18 |
| 0013.memory | A seen-before cell stays remembered, terrain drawn as last seen | Built | `game/src/fog.rs` | `a_cell_seen_before_but_not_now_is_remembered` | 2026-12-18 |
| 0013.hide | A remembered cell shows no unit or civilian, only its terrain | Built | `game/src/fog.rs` | `a_remembered_cell_hides_units_and_civilians_but_keeps_its_terrain` | 2026-12-18 |
| 0013.lastseen | The last-known position of a unit is not shown | Not built | none | none | 2026-12-18 |
| 0013.enemy | An enemy approaches only a squad unit it can see; otherwise it does not move toward one | Built | `enemy_ai.rs` `nearest_enemy` | `an_enemy_that_sees_no_one_does_not_approach` | 2026-12-18 |
| 0013.noshare | Enemies share no information with each other (except 0021) | Not built | none: no test shows one enemy's sight staying with it | none | 2026-12-18 |
| 0021.hidden | A civilian has a nature (Human or Window); the view does not show it | Built | `windows.rs` | `a_hidden_window_hashes_differently_from_a_person` | 2026-12-18 |
| 0021.turn | A witnessing Window turns into an enemy at the end of the round | Built | `windows.rs` `turned` | `a_window_that_witnesses_turns_into_an_enemy_at_the_end_of_the_round` | 2026-12-18 |
| 0021.turn2 | A Window that sees nothing stays a civilian; an ordinary witness never turns | Built | `windows.rs` | `a_window_that_sees_nothing_stays_a_civilian`, `an_ordinary_witness_never_turns` | 2026-12-18 |
| 0021.shared | A living Window that sees a squad unit shares that sight with every enemy | Built | `windows.rs` `window_sees` | `what_a_window_sees_every_enemy_knows` | 2026-12-18 |
| 0021.hash | A Window's nature is hashed only for Windows | Built | `replay.rs` | `a_hidden_window_hashes_differently_from_a_person` | 2026-12-18 |
| 0032.retries | Use the fixed fallback after eight unsuccessful variants | Built | `assembly.rs` | `retries_are_bounded_and_then_use_the_original_plan` | 2026-12-19 |
| 0032.scale | Section scale: 24 x 24 grid, two local levels for the prototype | Built | `prototype_map.rs` `PROTOTYPE_SIZE` = (24, 24, 2) | `golden_prototype_water_main_burst` | 2026-12-19 |
| 0032.fixture | Pump Street kept as a regression fixture with its golden replay | Built | `prototype_map.rs`, `tests/snapshots/` | `golden_prototype_water_main_burst` | 2026-12-19 |
| 0032.hierarchy | Campaign hierarchy: district, neighbourhood, property, floor range, section | Built | Fixed addresses in `sites.rs` | `every_address_round_trips_and_all_mission_occupants_can_reach_an_exit` | 2026-12-19 |
| 0032.pieces | First tiered kit with section, room or span and socket | Built | `assembly.rs` | `every_assembled_section_and_fixed_fallback_serves_all_contracts` | 2026-12-19 |
| 0032.assembly | Compatible hall and lane slots in apartments and markets | Built | `assembly.rs` | `campaign_seed_changes_structure_for_flats_and_market_lanes` | 2026-12-19 |
| 0032.address | Stable site and campaign selection independent of tactical rolls | Built | `assembly.rs` | `every_assembled_section_and_fixed_fallback_serves_all_contracts` | 2026-12-19 |
| 0032.contracts | Objective contracts: rescue, investigation, containment, infiltration, evacuation, combat | Built | Fixed contracts in `objectives.rs` | `every_section_can_host_each_objective_and_a_visiting_team` | 2026-12-19 |
| 0032.politics | Host, tenant, public and utility roles bound separately | Partly | `venues.rs` assigns hosts and utilities. Independent tenant selection remains open | `district_services_and_crowds_follow_the_address` | 2026-12-19 |
| 0032.validate | Patrol sight, dry routes, ports and contract checks for the first kit | Built | `assembly.rs` | `every_assembled_section_and_fixed_fallback_serves_all_contracts` | 2026-12-19 |
| 0032.replay | Versioned rooms, orientations, socket choices and controls | Built | `playtest.rs` | `recorded_rooms_and_console_use_survive_replay_and_reject_piece_changes` | 2026-12-19 |
| 0025.1 | Violence and noise make civilians afraid | Built | `civilians.rs` `Fleeing`, `battle.rs` `noise_of` | `a_hit_that_breaks_nothing_still_frightens_who_sees_it`, `a_shot_is_heard_eight_tiles_from_the_shooter` | 2026-12-18 |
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

Note on 0025.1: violence seen (a hit, even one that breaks nothing) and noise heard (crashes, shots, explosions) both frighten civilians, each with its own test. Built 2026-12-19 when ADR 0025 was amended.
