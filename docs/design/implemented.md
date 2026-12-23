# Implemented rules

[Design guide](README.md) · [Decision records](../decisions/README.md) · [Open questions](open-questions.md)

Each row tracks one rule from a decision record. **Built** means implemented with a named test. **Partly** means only part of the design is covered. **Not built** means design only. Keep the stable rule ID when updating a row. A decision’s approval status is independent of its implementation.

[The checker](../../scripts/check_implemented.py) verifies test names and coverage of decision records. Review the assertions to judge what the tests prove. The engine choice (0001) and visual decisions (0030 and 0031) are [documented separately](../decisions/README.md) and exempt from rule coverage.

| Jump to tests | Decision records |
| --- | --- |
| [Campaign and consequences](#campaign-and-consequences) | [0002](../decisions/0002-real-time-city-on-fixed-ticks.md) · [0015](../decisions/0015-minimal-city-layer.md) · [0033](../decisions/0033-city-sites-and-restoration.md) · [0012](../decisions/0012-scrutiny.md) · [0035](../decisions/0035-mission-consequences.md) · [0038](../decisions/0038-campaign-pressure.md) · [0042](../decisions/0042-tiered-policing.md) |
| [Squad and headquarters](#squad-and-headquarters) | [0017](../decisions/0017-headquarters-and-outposts.md) · [0027](../decisions/0027-unconscious-bleeding-out-and-captives.md) · [0029](../decisions/0029-soldier-progression.md) · [0037](../decisions/0037-campaign-soldiers.md) · [0039](../decisions/0039-founding-squad-and-recovery.md) · [0048](../decisions/0048-bureau-personnel.md) · [0050](../decisions/0050-catalogue.md) · [0016](../decisions/0016-research-structure.md) · [0024](../decisions/0024-equipment-and-loadouts.md) · [0022](../decisions/0022-enemy-gear-and-procurement.md) |
| [Turns and perception](#turns-and-perception) | [0003](../decisions/0003-ap-carryover-and-initiative.md) · [0007](../decisions/0007-line-of-sight-and-movement.md) · [0011](../decisions/0011-diagonal-movement.md) · [0019](../decisions/0019-facing-and-sight-arcs.md) · [0013](../decisions/0013-fog-of-war-and-enemy-sight.md) · [0014](../decisions/0014-idle-civilians-and-patrolling-enemies.md) · [0009](../decisions/0009-statuses.md) |
| [Combat and civilians](#combat-and-civilians) | [0023](../decisions/0023-ranged-combat-cover-and-watch.md) · [0040](../decisions/0040-tactical-targeting.md) · [0008](../decisions/0008-prototype-civilians-witnesses-and-standing.md) · [0025](../decisions/0025-civilians-flee-violence-and-noise.md) · [0028](../decisions/0028-rules-consistency-fixes.md) |
| [Maps and terrain](#maps-and-terrain) | [0032](../decisions/0032-map-generation.md) · [0034](../decisions/0034-section-operations.md) · [0004](../decisions/0004-tile-destruction-on-3d-grid.md) · [0010](../decisions/0010-surfaces.md) · [0026](../decisions/0026-gas-and-water-tanks.md) · [0036](../decisions/0036-interactive-terrain-forced-movement-and-falling.md) |
| [Creatures](#creatures) | [0018](../decisions/0018-non-human-enemy-roster.md) · [0020](../decisions/0020-silt-water-only-movement.md) · [0021](../decisions/0021-windows-turning-and-shared-sight.md) · [0041](../decisions/0041-multi-tile-creatures.md) · [0046](../decisions/0046-bulwark.md) · [0047](../decisions/0047-vatborn.md) |
| [Standalone missions](#standalone-missions) | [0043](../decisions/0043-east-ward-trial.md) · [0044](../decisions/0044-last-tram.md) · [0045](../decisions/0045-dry-ledger.md) |
| [Engineering](#engineering) | [0005](../decisions/0005-enforce-with-tools-before-rules.md) · [0006](../decisions/0006-simulation-boundaries.md) |

## Campaign and consequences

[Decisions and context](../decisions/README.md#campaign-and-consequences)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0002.realtime | The city layer runs in pausable real time with speeds, auto-pausing on decisions | Not built | none: the prototype moves in whole days on command (ADR 0015), not real time | none | 2026-12-19 |
| 0002.ticks | The simulation advances on fixed ticks (hours), so real time can drive the same end_day | Partly | `city.rs` counts days in city ticks (`heat::HOURS_PER_DAY`) | `waiting_decays_heat_and_pays_the_grant` | 2026-12-19 |
| 0015.funding | A campaign starts with funding and incidents to choose from | Built | `city.rs` `Campaign` | `a_campaign_starts_with_funding_and_incidents_to_choose_from` | 2026-12-19 |
| 0015.heat | Heat carries from one mission to the next in the same district | Built | `city.rs`, `heat.rs` | `heat_carries_from_one_mission_to_the_next_in_the_same_district` | 2026-12-19 |
| 0015.clock | Waiting a day decays heat and pays the grant | Built | `city.rs` | `waiting_decays_heat_and_pays_the_grant` | 2026-12-19 |
| 0015.debrief | Suppressing a report pays the full bill and applies host standing | Built | `city.rs` | `a_debrief_pays_the_cover_up_and_applies_the_standing_change` | 2026-12-19 |
| 0015.expose | An exposé cuts funding | Built | `city.rs` | `an_expose_cuts_funding` | 2026-12-19 |
| 0015.inquiry | An inquiry closes the district until it ends | Built | `city.rs` | `an_inquiry_closes_the_district_until_it_ends` | 2026-12-19 |
| 0015.triage | An incident left too long goes to its owner, at a cost in standing | Built | `city.rs` | `an_incident_left_too_long_goes_to_its_owner_at_a_cost_in_standing` | 2026-12-19 |
| 0033.sites | Addresses round-trip with distinct accessible layouts | Built | `sites.rs` `venues.rs` | `every_address_round_trips_and_all_mission_occupants_can_reach_an_exit` | 2026-12-19 |
| 0033.wards | Service runs, water, staff and civilian routines vary across districts | Built | `venues.rs` | `district_services_and_crowds_follow_the_address` | 2026-12-19 |
| 0033.desks | Tour shortcuts open records without spending a day or ordering work | Built | `city/office.rs`, `city.rs` | `vigil_tour_pages_through_the_live_rooms_without_advancing_the_campaign`, `room_desks_open_their_own_records_without_committing_orders` | 2026-12-23 |
| 0033.office | One crew restores funded rooms during waits and missions | Built | `headquarters.rs` `city.rs` | `restoration_is_paid_once_and_runs_during_waits_and_missions` | 2026-12-19 |
| 0033.tour | Tour all nine rooms without spending a day or changing work orders | Built | `office.rs` `city.rs` | `vigil_tour_pages_through_the_live_rooms_without_advancing_the_campaign` | 2026-12-23 |
| 0012.raise | Burning fire raises scrutiny once a round, however many cells burn | Built | `scrutiny.rs` | `each_round_ending_with_fire_adds_one_however_many_cells_burn` | 2026-12-19 |
| 0012.heat | A mission's scrutiny adds to its district and decays a day at a time | Built | `heat.rs` | `a_mission_adds_its_scrutiny_to_its_district_only`, `heat_decays_one_a_day_and_stops_at_zero` | 2026-12-19 |
| 0012.press | The press clock calls the press at a threshold during a mission | Built | `scrutiny.rs`, `civilians.rs` | `no_press_below_the_threshold`, `the_press_is_dispatched_at_the_threshold_and_arrives_after_its_travel` | 2026-12-19 |
| 0035.outcomes | Squad loss takes priority in every contract | Built | `objectives.rs` | `simultaneous_wipe_loses_combat` | 2026-12-19 |
| 0035.round | A final seal hold avoids next-round scrutiny | Built | `battle.rs` | `a_final_hold_does_not_start_a_phantom_round` | 2026-12-19 |
| 0035.sight | Melee behind a unit requires shared sight | Built | `enemy_ai.rs` | `rear_melee_requires_shared_sight` | 2026-12-19 |
| 0035.flank | Melee 80 front and 100 flank | Built | `battle.rs` | `the_same_roll_misses_in_front_and_lands_on_a_flank` | 2026-12-19 |
| 0035.deployment | Opening sightings and refusal safety | Built | `replay.rs` | `deployment_records_sight_and_a_refusal_cannot_change_the_crowd` | 2026-12-19 |
| 0035.medics | Medics prefer injured fleeing residents | Built | `factions.rs` | `medics_prefer_an_injured_fleeing_resident` | 2026-12-19 |
| 0035.exit | Press respect the courier exit | Built | `civilians.rs` | `press_keeps_the_courier_exit_clear` | 2026-12-19 |
| 0035.host | Standing affects future host invitations | Built | `city.rs` | `reputation_changes_future_invitations_at_the_property_owner` | 2026-12-19 |
| 0035.filing | Three filing choices, outside claims and heat fallout | Built | `results.rs` | `disclosure_forecasts_match_payment_heat_and_fallout` | 2026-12-19 |
| 0035.desk | Standalone Glasshouse trial forecasts and replays all three filings | Built | `disclosure.rs` | `glasshouse_forecasts_replay_every_filing_and_stop_after_three` | 2026-12-22 |
| 0035.sources | Named Pax lead helps once and a redacted Panorama story survives later suppression | Built | `disclosure.rs` | `pax_lead_cools_one_followup_and_panorama_keeps_its_redacted_story` | 2026-12-22 |
| 0035.brief | Sealed brief buys a stipend and current cut protection, publication can trigger an inquiry | Built | `disclosure.rs` | `senate_protection_only_offsets_a_current_cut_and_publicity_rearms_it` | 2026-12-22 |
| 0035.desk_ui | Standalone menu entry, previews, filing, restart and exit without a save | Built | `city/title/disclosure.rs` | `disclosure_desk_previews_files_restarts_and_returns_without_a_save` | 2026-12-22 |
| 0035.routes | Campaign testimony prices and combined host and recipient standing | Built | `disclosure.rs`, `city.rs` | `each_route_prices_testimony_and_combines_recipient_and_host_standing` | 2026-12-23 |
| 0035.lead | Campaign Pax referral removes up to 2 mission heat once | Built | `city.rs` | `pax_survives_wait_and_refusal_then_reduces_only_new_mission_heat_once` | 2026-12-23 |
| 0035.credit | Panorama covers up to 10 of the next priced witness bill | Built | `city.rs` | `panorama_never_pays_injuries_and_can_be_replaced_on_the_following_report` | 2026-12-23 |
| 0035.cover | Campaign Senate brief pays 10 now and offsets up to 30 of the next mission’s cut | Built | `city.rs` | `senate_stipend_is_immediate_but_protection_is_only_for_the_next_case` | 2026-12-23 |
| 0035.forecast | Custody is separate from the final projected faction balances and invitation thresholds | Built | `city/hud/standing.rs`, `city/hud.rs` | `forecasts_flag_both_thresholds_and_a_return_to_neutral`, `disclosure_controls_and_reload_match_the_simulation`, `vatborn_custody_and_research_survive_filing_and_reload` | 2026-12-23 |
| 0035.save | Recipient previews, cancellation, filing and journal replay including older decisions | Built | `saves.rs` | `disclosure_controls_and_reload_match_the_simulation` | 2026-12-23 |
| 0035.grant | Daily grant of 5 and 25-day restoration route | Built | `city.rs` | `restoring_the_office_on_grants_alone_takes_twenty_five_days` | 2026-12-20 |
| 0038.deadlines | Two eligible openings on even days, expiry and the map warning | Built | `city.rs`, `city/hud.rs` | `competing_cases_share_a_deadline_and_respect_district_capacity`, `both_expiring_cases_are_marked_on_the_city_map` | 2026-12-20 |
| 0038.fee | Alarm changes subsequent victory payments, including at the threshold | Built | `city.rs`, `pressure.rs` | `alarm_uses_starting_secrecy_and_only_reduces_the_victory_fee`, `secrecy_changes_the_press_clock_and_hearings_keep_the_campaign_playable` | 2026-12-20 |
| 0038.pacing | Older journals preserve the schedule through unfinished missions | Built | `saves.rs` | `v7_waits_keep_their_case_sequence_across_reloads`, `v7_active_mission_keeps_its_original_day_until_settled` | 2026-12-20 |
| 0038.secrecy | Disclosure, press, hearings and play at zero secrecy | Built | `pressure.rs`, `city.rs` | `secrecy_changes_the_press_clock_and_hearings_keep_the_campaign_playable`, `routine_and_injury_only_filings_do_not_reveal_the_horror` | 2026-12-20 |
| 0038.aid | Emergency Senate hire and next victory obligation | Built | `city.rs` | `senate_aid_after_a_wipe_costs_standing_and_the_next_win` | 2026-12-20 |
| 0038.spread | Expiry, defeat, containment and investigation | Built | `pressure.rs` | `spread_is_local_and_heat_decay_cannot_erase_it`, `investigation_and_containment_recover_different_amounts` | 2026-12-20 |
| 0038.encounter | Extra hidden Window, water and Silt | Built | `battle/awareness.rs` | `spread_protects_the_staff_and_adds_a_flooded_encounter` | 2026-12-20 |
| 0038.outbreak | Bias new tasks toward containment and preserve variety | Built | `city.rs` | `outbreaks_bias_new_calls_without_replacing_the_whole_case_mix` | 2026-12-20 |
| 0038.investigators | Alarm attracts Panorama or Pax at low heat | Built | `city.rs`, `factions.rs` | `alarm_can_attract_investigators_even_in_a_cool_district` | 2026-12-20 |
| 0038.recording | Rebuild a pressured encounter and reject changed conditions | Built | `playtest.rs` | `a_recorded_outbreak_rebuilds_the_encounter_and_validates_pressure` | 2026-12-20 |
| 0038.alarm | Civilian panic reaches farther | Built | `civilians.rs` | `public_alarm_spreads_fear_farther_without_creating_witnesses` | 2026-12-20 |
| 0038.search | Investigate a location and require sight to attack | Built | `enemy_ai.rs` | `investigation_searches_without_attacking_an_unseen_target` | 2026-12-20 |
| 0038.upgrade | Legacy waits, witness bills and grants survive migration | Built | `saves.rs`, `results.rs` | `legacy_waits_survive_upgrading_and_new_days_use_the_new_grant`, `pre_pressure_missions_keep_their_old_bills_and_grants` | 2026-12-20 |
| 0042.coverage | Areas have four tiers with a single listed public occupant on paid premises | Built | `policing.rs`, `venues.rs`, `surround.rs` | `every_section_has_a_service_and_only_paid_sites_list_an_occupant`, `every_section_can_host_each_objective_and_a_visiting_team` | 2026-12-21 |
| 0042.response | Area bonuses affect Pax bids while keeping availability and host rules | Built | `factions.rs`, `city.rs` | `gold_changes_the_bid_without_double_booking_pax` | 2026-12-21 |
| 0042.escort | Pax prioritises a listed person, falls back if already leaving and previews the escort in sight | Built | `factions.rs`, `battle_view.rs`, `hud.rs` | `pax_prefers_the_listed_occupant_and_falls_back_when_already_leaving`, `pax_hover_only_names_visible_people_and_uses_the_live_plan`, `pax_starts_in_the_field_without_an_extra_decision` | 2026-12-21 |
| 0042.reports | Actual exit fulfils the contract independently of the Bureau evacuation count | Built | `policing.rs`, `results.rs` | `pax_can_finish_its_escort_while_the_bureau_still_has_work`, `pax_result_never_replaces_or_increments_the_evacuation_count` | 2026-12-21 |
| 0042.replay | Preserve earlier bids and escorts across journal upgrades and replay new missions | Built | `saves.rs`, `playtest.rs`, `battle/encoding.rs` | `older_campaigns_and_recordings_keep_the_original_staffed_lineup`, `old_dispatch_bids_survive_a_new_day_and_a_second_reload`, `complete_dispatches_replay_through_their_outcomes` | 2026-12-21 |
| 0042.deferred | Personal and employer policies, confidentiality and jurisdiction | Not built | none | none | 2026-12-21 |

## Squad and headquarters

Coverage refers to this build. The [chapter](opening-chapter.md#playable-investigation) and [personnel](personnel.md#playable-files) rows cover both the standalone investigation and the connected campaign. The current [Orchard Row evacuation](opening-chapter.md#playable-orchard-row-study) is covered under 0034.

[Decisions and context](../decisions/README.md#squad-and-headquarters)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0017.hq | One dug-out headquarters that grows by digging down | Not built | none | none | 2026-12-19 |
| 0017.outposts | Two or three leased outposts from factions | Not built | none | none | 2026-12-19 |
| 0017.staff | Staff are pools capped by quarters, with salaries and exposure | Not built | none | none | 2026-12-19 |
| 0027.pull | Pull a downed civilian into the vacated tile for a step plus 1 AP. Fire can spread back | Built | `battle/rescue.rs` | `pull_and_treat_prevents_the_relapse_on_a_burning_tile`, `blocked_pull_and_unsafe_set_down_leave_positions_and_ap_intact` | 2026-12-21 |
| 0027.carry | Carry one patient at double movement cost, treat or set down and hand over at an exit | Built | `battle/rescue.rs` | `carrying_prices_routes_and_delivers_the_patient_once_in_replay`, `blocked_pull_and_unsafe_set_down_leave_positions_and_ap_intact`, `click_and_tile_menu_offer_the_same_civilian_first_aid` | 2026-12-21 |
| 0027.transit | Bleeding continues in transit, carrier death frees the patient, trial extraction includes the passenger | Built | `civilians/health.rs`, `battle/trial.rs` | `passengers_keep_bleeding_and_are_released_if_the_carrier_dies`, `carrying_mira_through_extraction_earns_caisson_once` | 2026-12-21 |
| 0027.routes | Pull keeps the patient in sight. Lifts cost double and press handover preserves crew status | Built | `battle/rescue.rs`, `civilians.rs` | `orchard_pull_keeps_the_patient_in_view_for_first_aid`, `an_east_ward_carrier_can_take_the_lift_and_leave_with_the_nurse`, `rescuing_press_does_not_replace_the_crew_or_count_as_a_bystander` | 2026-12-21 |
| 0027.unconscious | Stabilised campaign agents wake after three skipped turns at one HP | Built | `battle/casualties.rs` | `adjacent_rescue_costs_two_and_wakes_after_three_skips` | 2026-12-20 |
| 0027.bleedout | A bleeding campaign agent dies after three skipped turns or another lethal hit | Built | `battle/casualties.rs` | `bleeding_expires_and_a_second_hit_is_fatal` | 2026-12-20 |
| 0027.commands | Stabilise for 2 AP, restraint pending | Partly | `battle/casualties.rs` | `adjacent_rescue_costs_two_and_wakes_after_three_skips` | 2026-12-20 |
| 0027.captives | A restrained captive stays down and no longer wakes | Not built | none | none | 2026-12-19 |
| 0027.capture_all | Every enemy with hit points can be knocked out by a non-lethal last hit and restrained | Not built | none | none | 2026-12-22 |
| 0029.use | Ranged hits on enemies give credit, misses and melee do not | Built | `battle.rs` | `missed_shots_and_melee_give_no_aim_credit` | 2026-12-20 |
| 0029.aim | Aim gains one per two hits up to four per mission and thirty overall | Built | `soldiers.rs` | `aim_credit_and_stat_caps_hold_across_missions` | 2026-12-20 |
| 0029.toughness | Toughness adds one HP per survival up to ten extra | Built | `soldiers.rs` | `aim_credit_and_stat_caps_hold_across_missions` | 2026-12-20 |
| 0029.reflex | Reflex grows initiative, so veterans act before every prototype enemy | Partly | `battle/casualties.rs` | `reflex_can_change_the_opening_actor_without_creating_extra_ap` | 2026-12-20 |
| 0029.gains | Gains take effect once at debrief | Built | `city.rs` | `debrief_recovers_agents_promotes_reserves_and_applies_real_hits_once` | 2026-12-20 |
| 0029.knacks | At most KNACK_CAP knacks per soldier, earned by deeds | Built | `soldiers/knacks.rs` | `last_slot_follows_the_first_completed_deed_and_unlocks_only_on_return` | 2026-12-20 |
| 0037.usher-patients | Usher excludes downed civilians from the group order and preview | Built | `battle/knacks.rs` | `usher_group_excludes_patients_who_cannot_follow_the_order` | 2026-12-21 |
| 0037.spotter | First sightings earn one assist for timely teammate damage | Built | `battle/spotting.rs` | `spotting_assist_requires_a_teammate_and_counts_each_enemy_once`, `sixth_assist_unlocks_at_debrief_and_a_legacy_lineup_cannot_earn_it` | 2026-12-20 |
| 0037.deadeye | Deadeye halves the Aimed cover penalty and preserves the protecting part | Built | `ranged.rs` | `deadeye_changes_only_aimed_cover_and_replays_the_forecast` | 2026-12-20 |
| 0037.anatomist | Anatomist allows Standard to disable exposed organs and takes precedence on a simultaneous final slot | Built | `battle.rs`, `battle/stoker.rs` | `anatomist_needs_a_functioning_exposed_organ_and_legacy_attempts_keep_old_deeds`, `specialist_deeds_unlock_on_return_and_anatomist_wins_a_simultaneous_last_slot` | 2026-12-20 |
| 0037.icons | Headquarters and forecasts share the seven Knack symbols | Built | `knack_icons.rs`, `battle_view/targeting.rs` | `each_knack_has_a_distinct_png_in_the_asset_root`, `specialist_icons_follow_mode_cover_and_exposure`, `spotter_icon_matches_target_and_cached_destination_then_clears` | 2026-12-20 |
| 0037.mark | Ally bonus requires independent sight and hidden movement stays hidden | Built | `ranged.rs`, `battle/spotting.rs` | `mark_helps_only_allies_and_never_tracks_hidden_movement`, `campaign_deployment_marks_before_the_first_order_and_changes_the_roll` | 2026-12-20 |
| 0037.quickdraw | First Quick per activation costs half an AP less | Built | `battle.rs`, `ranged.rs` | `quickdraw_is_once_per_activation_even_after_delay_and_a_miss`, `quickdraw_accumulates_over_missions_and_ignores_pre_knack_attempts` | 2026-12-20 |
| 0037.sentinel | Sentinel can react to two distinct steps for one payment | Built | `battle.rs`, `battle/knacks.rs` | `sentinel_charges_once_and_reacts_on_two_distinct_steps` | 2026-12-20 |
| 0037.medic | Medic revives immediately with recovery still due | Built | `battle/casualties.rs` | `medic_revives_immediately_without_erasing_recovery` | 2026-12-20 |
| 0037.usher | Only completed evacuations earn Usher and the group order respects sight | Built | `battle/knacks.rs` | `usher_needs_real_exits_and_groups_only_visible_neighbours_for_one_ap` | 2026-12-20 |
| 0037.knacks | Roster and debrief distinguish earned and pending knacks | Built | `city/hud/files.rs`, `results/team.rs` | `earned_knacks_update_existing_action_previews_without_spending`, `knack_profiles_show_progress_without_changing_the_campaign`, `debrief_distinguishes_new_knacks_from_partial_progress` | 2026-12-23 |
| 0037.deeds | Recordings retain partial and completed milestones | Built | `playtest.rs` | `recordings_preserve_earned_knacks_and_partial_progress` | 2026-12-20 |
| 0037.practice | Direct hits train the selected mode for the returning agent | Built | `battle.rs`, `soldiers.rs`, `ranged.rs` | `quick_and_guard_train_independently_at_debrief_and_follow_the_person`, `a_stray_enemy_hit_only_trains_general_aim`, `a_single_mode_point_changes_the_matching_seeded_roll` | 2026-12-20 |
| 0037.caps | Proficiency has separate mission and career caps per mode | Built | `soldiers.rs` | `aimed_improves_only_its_own_mode_and_respects_both_caps` | 2026-12-20 |
| 0037.profile | The roster lists each bonus and the debrief shows portraits, outcomes and actual gains in deployment order | Built | `city/hud/files.rs`, `results/team.rs` | `recruitment_at_hq_survives_autosave_and_charges_once`, `debrief_shows_actual_mode_gains_and_progress_after_caps`, `debrief_follows_dispatch_order_and_preserves_recovery_and_direct_help`, `scrolling_a_long_debrief_leaves_the_map_camera_still` | 2026-12-23 |
| 0037.compatibility | Staffed attempts retain their original growth rules on upgrade | Built | `saves.rs`, `playtest.rs`, `city.rs` | `older_campaigns_and_recordings_keep_the_original_staffed_lineup`, `old_staffed_missions_do_not_grant_retroactive_practice` | 2026-12-20 |
| 0037.deployment | Four prototype starters can grow to six on ordinary missions while older deployments retain their original seats | Built | `soldiers.rs`, `battle/casualties.rs`, `city.rs`, `saves.rs`, `playtest.rs` | `ordinary_dispatch_grows_from_four_to_six_without_changing_old_assignments`, `six_agents_have_clear_starting_positions_in_every_section`, `six_agent_dispatch_keeps_seat_order_through_recording_restart_reload_and_debrief` | 2026-12-21 |
| 0037.names | The first 48 regular files have distinct given names and portraits. Later repeated names carry the service number in squad lists | Built | `soldiers.rs`, `portraits.rs` | `regular_names_are_distinct_until_repeats_get_service_numbers`, `offers_use_every_regular_portrait_before_names_repeat`, `every_portrait_is_a_distinct_square_png` | 2026-12-23 |
| 0037.roster | Hiring spends funds once and survives reload | Built | `city.rs` | `recruitment_at_hq_survives_autosave_and_charges_once` | 2026-12-20 |
| 0037.recovery | Reserves replace recovering agents for two days | Built | `soldiers.rs` | `debrief_recovers_agents_promotes_reserves_and_applies_real_hits_once` | 2026-12-20 |
| 0037.carry | A carrier and patient leave together, with bleeding and stabilisation clocks preserved | Built | `battle/withdrawal.rs` | `tram_patient_exits_once_with_carrier_and_replays_without_a_death`, `carrying_does_not_stop_bleeding_and_only_living_passengers_arrive`, `a_carried_patient_can_be_stabilised_but_wakes_only_after_set_down` | 2026-12-21 |
| 0037.interruption | A prone or knocked-down carrier drops the passenger. Area damage counts each occupant once | Built | `battle/withdrawal.rs` | `carrier_interruption_drops_patient_and_a_living_patient_can_be_lifted_again`, `a_shared_cell_takes_one_blast_hit_per_person`, `collision_with_a_carrier_drops_the_patient_and_hits_the_standing_agent` | 2026-12-21 |
| 0037.defeat | Defeat follows when nobody stands or got out and down agents have no sight | Built | `battle/casualties.rs` | `losing_every_standing_agent_ends_combat_before_the_timer_expires` | 2026-12-20 |
| 0037.loss | A replacement takes a vacant slot with a new identity | Built | `city.rs` | `losing_the_squad_requires_new_people_and_never_reuses_an_identity` | 2026-12-20 |
| 0037.save | Rescue timers persist through both replay formats | Built | `playtest.rs` | `clicking_a_bleeding_ally_and_reloading_preserves_the_wake_clock` | 2026-12-20 |
| 0037.legacy | Compatible older battles retain anonymous units | Built | `saves.rs` | `anonymous_v4_attempt_keeps_its_original_squad_on_upgrade` | 2026-12-20 |
| 0037.replay | Veteran stats persist into the next journal and tactical replay | Built | `saves.rs` | `containment_can_finish_after_reopening_halfway_through_the_hold` | 2026-12-20 |
| 0039.below | A sighting or later emergency opens B42. The ledger marks the post, the trace opens a shortcut and a captive Tomas volunteers the gate code. Das has a separate rescue record | Built | `city/opening.rs`, `battle/shift.rs`, `saves.rs` | `emergency_reaches_das_without_a_sighting_and_keeps_the_first_encounter`, `das_stays_safe_when_the_last_agent_is_lost_without_reading_the_clock`, `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro`, `free_tomas_opens_the_gate_then_takes_only_an_unsecured_roll` | 2026-12-22 |
| 0039.returnees | A single report after B42 reflects confirmed rescues or a separate incident. The original roll advances the report by a day. The file preserves custody and the inspection register | Built | `city/research.rs`, `city/hud/files/returnees.rs` | `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro`, `das_stays_safe_when_the_last_agent_is_lost_without_reading_the_clock`, `free_tomas_opens_the_gate_then_takes_only_an_unsecured_roll`, `a_separate_incident_opens_one_assessment_without_evidence_or_rescues` | 2026-12-23 |
| 0039.roll | A free Tomas opens the gate after three rounds and tries to take the roll after seven. The desk preserves the 06:42 record independently of rescue and possession of the original | Built | `battle/shift.rs`, `battle_view/shift.rs`, `playtest.rs` | `free_tomas_opens_the_gate_then_takes_only_an_unsecured_roll`, `third_shift_without_a_ledger_reveals_the_post_at_the_time_desk`, `shift_recordings_keep_all_seven_combinations_of_prior_leads` | 2026-12-22 |
| 0039.early-ward | Patients walk towards the sealed door. Evacuation interrupts the walk. Rescues, the log and transfer persist separately. Only a live transfer earns standing | Built | `battle/early_ward.rs`, `city/opening.rs`, `playtest.rs` | `the_early_ward_repeats_until_filed_and_an_empty_transfer_earns_nothing`, `a_patient_can_be_screened_after_a_failed_evacuation_with_either_custodian`, `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro` | 2026-12-23 |
| 0039.cure | Squad diagnosis, isolation and reliable reclamation preserve the survivor's career | Not built | none | none | 2026-12-20 |
| 0039.extract | Stay after completion, recover a clear field or extract, with contract and personnel settled separately | Built | `battle/withdrawal.rs`, `objectives.rs`, `battle_view/hud/menu.rs` | `completed_contract_waits_for_close_and_secure_field_recovers_the_wounded`, `last_exit_recovers_a_held_field_even_when_the_contract_failed`, `a_finished_contract_needs_someone_home_and_a_wrong_exit_loses_the_courier_task`, `orchard_exit_preview_names_the_founder_and_cancels_without_spending_the_turn`, `a_wrong_exit_redirects_the_remaining_squad_without_ending_their_turns` | 2026-12-21 |
| 0039.finale | Tomas can oppose the player in the finale if his circumstances and the chosen ending allow it. Treatment and allegiance are separate | Not built | none | none | 2026-12-21 |
| 0039.handoff | The opening files once before day one, keeps founder identities, findings and casualties and opens two full deadlines | Built | `city/opening.rs`, `soldiers.rs`, `saves.rs` | `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro`, `opening_settles_injury_death_and_disclosure_before_the_first_day`, `opening_rejects_an_ordinary_save_without_replacing_it` | 2026-12-21 |
| 0039.help | Concurrent requests respect each faction's availability, obligations and independent control | Not built | none | none | 2026-12-20 |
| 0039.inspector | One inspector can be rescued independently of Tomas. Failure and local handling leave the lead unresolved | Built | `city/service.rs`, `city/hud/files.rs` | `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro`, `opening_records_radio_and_a_wipe_leaves_the_inspector_call_open` | 2026-12-21 |
| 0039.investigation | Either lead order reveals the key and departure anomaly before Tomas shares the lift recording | Built | `battle_view/hud/morning.rs`, `orchard.rs`, `ambience/synth.rs` | `both_orchard_leads_reveal_the_same_case_and_replay_the_founders_walk`, `restarting_the_investigation_clears_the_evidence_and_restores_the_party`, `orchard_clues_use_the_displayed_shortcuts_and_accept_map_clicks`, `lift_recording_has_two_distinct_taps_then_stops` | 2026-12-21 |
| 0039.large | Major operations admit eight and exceptional operations admit two squads of six | Not built | none | none | 2026-12-21 |
| 0039.missing | A later dispatch can recover the same person in the same district. Recurring adversaries remain planned | Partly | `soldiers.rs`, `saves.rs` | `missing_agent_can_be_carried_home_in_the_same_district_with_their_original_identity`, `a_missing_case_stays_open_until_death_or_return_even_with_a_full_roster`, `containment_can_finish_after_reopening_halfway_through_the_hold` | 2026-12-21 |
| 0039.opening | One of six founders disappears in both versions of the opening. Further losses are avoidable | Built | `battle_view/hud/morning.rs`, `orchard.rs` | `empty_lift_keeps_both_stairs_and_the_other_five_badges`, `restarting_during_the_ride_or_from_the_file_restores_six`, `five_founders_can_finish_the_search_and_replay_the_evacuation` | 2026-12-22 |
| 0039.records | HQ tracks Tomas and all five inspectors. Only a rescue supplies testimony. The lower register adds a lead for Das | Built | `city/opening.rs`, `city/hud/files/squad.rs` | `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro`, `holding_the_last_lift_recovers_the_stolen_ledger_without_tracing_or_winning` | 2026-12-22 |
| 0039.title | New Campaign reserves a fresh opening slot. Continue and Load validate existing journals. Developer trials run independently | Built | `city/title.rs`, `saves.rs` | `title_new_campaign_protects_existing_files_and_continue_resumes_the_lift`, `continue_selects_the_newest_journal_and_load_can_reach_the_oldest`, `loading_a_missing_slot_stays_on_the_menu_and_never_creates_a_replacement`, `settings_and_developer_playtests_leave_the_campaign_unstarted`, `developer_pages_return_from_a_creature_and_a_city_section_without_saving` | 2026-12-22 |
| 0039.search | The first squad sighting starts evacuation. Early rescues count and the radio is optional | Built | `orchard.rs`, `objectives.rs`, `battle/encoding.rs`, `playtest.rs` | `early_evacuation_counts_but_cannot_skip_contact`, `the_duty_desk_is_optional_and_the_first_sighting_sticks`, `five_founders_can_finish_the_search_and_replay_the_evacuation` | 2026-12-21 |
| 0039.taps | Two Taps can recur until a sighting. Ren or the lift log identifies Tomas. The squad can trace, copy, detain and evacuate together | Built | `battle/taps.rs`, `battle_view/passage.rs`, `playtest.rs` | `two_taps_opens_from_developer_playtests_without_creating_a_save`, `two_taps_standalone_marks_the_lift_and_traces_from_the_agent_menu`, `leaving_before_contact_preserves_the_lead_and_refuses_a_mismatched_report`, `ignored_manifest_returns_and_the_log_identifies_tomas_without_a_founder`, `holding_the_last_lift_recovers_the_stolen_ledger_without_tracing_or_winning`, `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro` | 2026-12-22 |
| 0048.assistance | Debrief identifies direct help from deployment records and replay preserves attribution across journal upgrades | Built | `battle/casualties.rs`, `battle.rs`, `results.rs`, `results/team.rs`, `replay.rs`, `saves.rs` | `only_a_direct_order_and_a_confirmed_exit_name_the_staff_guide`, `clicking_a_bleeding_ally_and_reloading_preserves_the_wake_clock`, `shared_rescue_uses_permanent_ids_and_a_volunteer_waits_for_recovery`, `rin_and_elias_survive_squad_review_restart_reload_and_debrief` | 2026-12-23 |
| 0048.attributes | Five attributes vary at recruitment with shared ceilings and discipline-specific expertise | Partly | `soldiers/personnel.rs`, `saves.rs` | `applicants_trade_starting_bonuses_and_share_growth_limits`, `old_hires_keep_zero_bonuses_after_upgrading_the_journal` | 2026-12-20 |
| 0048.career | Individual terms, payroll, training and transfers retain earned qualifications and service | Not built | none | none | 2026-12-20 |
| 0048.commendations | First Responder, Lifesaver and Veteran credit the actor once, preview at debrief and persist in service records | Built | `city/service/recognition.rs`, `results/team.rs`, `city/hud/files/personnel.rs`, `city/hud/files/squad.rs`, `symbols.rs` | `ribbons_count_distinct_patients_and_returns_once_including_failed_cases`, `later_death_preserves_the_intervention_without_creating_trust`, `rin_and_elias_survive_squad_review_restart_reload_and_debrief`, `the_sheets_match_their_vectors_and_have_clear_gutters` | 2026-12-23 |
| 0048.contacts | References and friends can become rescue targets with distinct dispositions and dated service entries | Built | `city/service.rs`, `city/hud/files/squad.rs` | `a_reference_waits_for_a_free_ward_and_local_handling_is_not_a_rescue`, `an_absent_agent_gets_the_contact_outcome_without_mission_credit`, `other_applicants_use_their_own_workplace_and_earlier_hires_preserve_the_schedule`, `rin_and_elias_survive_squad_review_restart_reload_and_debrief` | 2026-12-20 |
| 0048.duty | Certified specialists deploy in ordinary places and cannot also work at headquarters | Not built | none | none | 2026-12-20 |
| 0048.exposure | Field and lab personnel distinguish stress, persistent exposure and active compromise | Not built | none | none | 2026-12-20 |
| 0048.memorial | Headquarters opens original service records for confirmed deaths and shows verified contributions | Built | `city/service.rs`, `city/hud/files/squad.rs` | `memorial_opens_the_original_file_after_a_wipe_and_reload`, `losing_the_squad_requires_new_people_and_never_reuses_an_identity` | 2026-12-21 |
| 0048.mentors | Course records identify instructors and preserve progress through staff changes | Not built | none | none | 2026-12-21 |
| 0048.person | Founders and later hires share persistent identities, personal connections and event histories | Partly | `soldiers/personnel.rs`, `city/hud/files/personnel.rs` | `applications_have_plausible_dates_homes_and_distinct_values`, `personnel_files_preview_and_restore_the_same_application` | 2026-12-20 |
| 0048.replacements | Experienced referrals and continued access to teaching help rebuild after losing the field team | Not built | none | none | 2026-12-21 |
| 0048.selection | Review and validate a squad before using the case, persist the chosen order | Built | `soldiers.rs`, `city.rs`, `saves.rs` | `chosen_squad_rejects_invalid_or_recovering_agents_without_taking_the_case`, `rin_and_elias_survive_squad_review_restart_reload_and_debrief` | 2026-12-20 |
| 0048.strength | Strength mitigates burdens with fixed equipment slots and carrying open to all field staff | Not built | none | none | 2026-12-20 |
| 0048.trust | Attributed help creates shared memories, directional trust and voluntary offers with a portrait and remembered site on later calls | Built | `city/service.rs`, `city/hud/files/squad.rs` | `shared_rescue_uses_permanent_ids_and_a_volunteer_waits_for_recovery`, `later_death_preserves_the_intervention_without_creating_trust`, `a_later_call_prioritises_the_latest_help_then_the_lowest_service_id`, `the_report_can_earn_trust_at_headquarters_but_never_self_trust`, `rin_and_elias_survive_squad_review_restart_reload_and_debrief` | 2026-12-23 |
| 0049.deployment | Pax and in-house Amarant teams act independently in initiative without sharing sight or taking a Bureau turn | Built | `battle/responders.rs`, `battle_view/hud.rs` | `independent_teams_share_initiative_but_keep_their_own_assignments`, `pax_starts_in_the_field_without_an_extra_decision` | 2026-12-22 |
| 0049.assignments | Teams spend movement and assistance AP, respect staff and client priorities and leave the contract result independent | Built | `battle/responders.rs`, `factions.rs` | `independent_teams_share_initiative_but_keep_their_own_assignments`, `evacuation_request_and_standing_determine_discretionary_support`, `pax_can_finish_its_escort_while_the_bureau_still_has_work`, `amarant_waits_for_a_bureau_order_and_escorts_its_own_staff`, `complete_dispatches_replay_through_their_outcomes` | 2026-12-22 |
| 0049.morale | Visible danger, injury or partner loss ends unfinished work without deciding victory | Built | `battle/responders.rs` | `nearby_danger_changes_morale_but_responders_never_decide_victory`, `injured_pair_returns_to_post_before_finishing_an_escort`, `responders_report_sightings_and_stand_down_after_losing_a_partner` | 2026-12-22 |
| 0049.consequences | Surviving witnesses file accounts and losses affect employer standing and future discretionary help | Built | `results.rs`, `city.rs` | `responders_report_sightings_and_stand_down_after_losing_a_partner`, `team_losses_affect_only_the_employer_and_future_cooperation`, `evacuation_request_and_standing_determine_discretionary_support` | 2026-12-22 |
| 0049.replay | Preserve earlier dispatches across upgrades and replay team cooperation and progress | Built | `saves.rs`, `playtest.rs`, `battle/responders.rs` | `active_v18_dispatch_keeps_coverage_through_two_reloads`, `seeded_v19_dispatch_keeps_seed_and_coverage_through_two_reloads`, `coverage_and_independent_recordings_preserve_their_own_teams`, `independent_teams_share_initiative_but_keep_their_own_assignments` | 2026-12-22 |
| 0050.facts | Every creature, surface and cloud kind has a card or an explicit exemption, with facts read from the rule constants | Built | `catalogue.rs` | `every_creature_surface_and_cloud_has_a_card`, `creature_cards_match_the_units_in_play`, `every_fact_cites_a_built_rule_in_the_ledger` | 2026-12-23 |
| 0050.reference | The committed rules reference matches the page generated from the simulation | Built | `examples/reference.rs` | `the_committed_reference_matches_the_simulation` | 2026-12-23 |
| 0050.sightings | A creature card is earned when the squad first sees it, even on a failed mission, and survives a reload | Built | `battle/encounters.rs`, `catalogue/progress.rs`, `city.rs` | `the_team_reports_only_the_creatures_it_saw`, `a_failed_mission_still_files_its_first_sighting`, `vatborn_custody_and_research_survive_filing_and_reload` | 2026-12-23 |
| 0050.spoilers | Missing cards are never shown or counted, and an unturned Window is never hinted at | Built | `catalogue/progress.rs`, `city/hud/files/catalogue.rs` | `an_unturned_window_never_reaches_the_catalogue`, `studying_an_unseen_creature_adds_no_card`, `paging_visits_every_article_and_only_earned_cards` | 2026-12-23 |
| 0050.stages | A creature card gains lines from defeats and completed studies, and defeats never reveal a research finding | Built | `catalogue.rs`, `catalogue/progress.rs` | `defeats_across_missions_fill_in_what_a_team_could_see`, `only_a_study_reveals_a_research_finding`, `a_study_explains_the_bulwark_without_waiting_for_defeats` | 2026-12-23 |
| 0050.words | Every number on a card or article comes from a fact. Prose contains no digits | Built | `city/hud/files/catalogue.rs` | `numbers_on_a_card_come_only_from_facts`, `article_numbers_come_only_from_facts_and_secrets_stay_out` | 2026-12-23 |
| 0050.articles | Articles on the factions, the city, the Bureau and the rules are open from day one and hold no story secrets | Built | `city/hud/files/catalogue/articles.rs` | `article_numbers_come_only_from_facts_and_secrets_stay_out`, `paging_visits_every_article_and_only_earned_cards` | 2026-12-23 |
| 0050.accounts | Quoted accounts are signed by two different people, and every faction page has a pair | Built | `city/hud/files/catalogue.rs`, `city/hud/files/catalogue/articles.rs` | `accounts_come_from_different_people_and_every_faction_has_them` | 2026-12-23 |
| 0050.pictures | Every page has its own square picture, and those without a painting are listed | Built | `city/hud/files/catalogue.rs`, `scripts/crop_catalogue.py` | `every_page_has_its_own_square_picture_and_no_picture_is_left_over`, `every_stand_in_picture_is_listed_as_still_to_paint` | 2026-12-23 |
| 0050.observed | A behaviour the squad watches adds its line, and tactical hints wait for the line | Not built | none (proposed) | none | 2026-12-23 |
| 0016.screening | Only evacuated patients receive findings after a baseline and one paid order. Missing evidence and hospital custody each add a day | Built | `city/research.rs`, `city/hud/files/returnees.rs`, `saves.rs` | `a_patient_can_be_screened_after_a_failed_evacuation_with_either_custodian`, `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro` | 2026-12-23 |
| 0016.assessment | The optional lab order costs funding, exposure and local spread once. A day later the lab files a baseline without diagnosing anyone. Save and load preserve both stages | Built | `city/research.rs`, `saves.rs`, `city/hud/files/returnees.rs` | `a_separate_incident_opens_one_assessment_without_evidence_or_rescues`, `morning_shift_reloads_at_the_lift_files_once_and_rescues_okoro` | 2026-12-23 |
| 0016.heat | Heat organ study spends funding, raises exposure and spread and briefs future squads | Built | `city/research.rs`, `battle/stoker.rs` | `a_paid_study_takes_one_city_day_and_briefs_every_later_squad` | 2026-12-20 |
| 0016.web | Research is an evidence-driven web, open from day one | Partly | U3, U8 and the two Returnees orders in `city/research.rs` | `stoker_samples_require_a_successful_case_and_a_restored_lab`, `cleared_wing_offers_exactly_one_body_and_the_lab_can_file_u3` | 2026-12-22 |
| 0016.vatborn | Retained tissue unlocks U3. A funded study in the open lab adds exposure and local spread and files the finding after one day | Built | `city/research.rs`, `saves.rs` | `cleared_wing_offers_exactly_one_body_and_the_lab_can_file_u3`, `vatborn_custody_and_research_survive_filing_and_reload` | 2026-12-22 |
| 0016.custody | Inspection, research, sharing and preservation respect condition, custody and who knows each fact | Partly | Vatborn custody in `city.rs` | `cleared_wing_offers_exactly_one_body_and_the_lab_can_file_u3` | 2026-12-22 |
| 0016.enquiries | Routine leads proceed together until a cost, risk, disclosure or irreversible step requires a decision | Not built | none | none | 2026-12-20 |
| 0016.sharing | A finished project can be given to a faction for money or standing | Not built | none | none | 2026-12-19 |
| 0016.revelation | Three revelations gate the acts as case boards | Not built | none (proposed, not decided) | none | 2026-12-19 |
| 0016.creatures | Every creature kind has a study and a hybrid technology | Not built | none (proposed; U8's study only) | none | 2026-12-22 |
| 0016.live | A live specimen adds a second finding to its kind's study | Not built | none (proposed) | none | 2026-12-22 |
| 0024.1 | Six slots, no weight, no swapping: main weapon, secondary, armour, two belt, backpack | Partly | `battle.rs` `Unit::weapon` (main weapon only) | `weapon_is_a_plain_value` | 2026-12-18 |
| 0024.1b | The secondary slot holds a sidearm or a melee weapon, not both | Not built | none | none | 2026-12-18 |
| 0024.2 | Ablative armour: armour points soak damage before HP | Not built | none | none | 2026-12-18 |
| 0024.3 | Belt items are used up; throws land exactly; charges go off next turn | Not built | none | none | 2026-12-18 |
| 0024.4 | Magazines for every gun in the main game; none in the prototype | Not built | none (prototype has no ammunition, as intended) | none | 2026-12-18 |
| 0024.5 | Dropped gear can be picked up for 1 AP | Not built | none | none | 2026-12-18 |
| 0024.6 | Armoury with provenance; loadouts refill from stock | Not built | none | none | 2026-12-18 |
| 0024.7 | Recovery depends on holding the field | Not built | none | none | 2026-12-18 |
| 0024.8 | Prototype set: carbine, pistol, knife, unarmed strike, vest, canister, charge | Partly | `ranged.rs` `CARBINE`; melee constants in `battle.rs` | `weapon_is_a_plain_value`, `a_diagonal_attack_lands_and_keeps_its_whole_ap_cost` | 2026-12-18 |
| 0022.escalate | Creatures escalate by kind (built); humans escalate by gear (not built) | Partly | `battle.rs` `UnitKind` covers the kind half; no human gear exists | `a_window_that_witnesses_turns_into_an_enemy_at_the_end_of_the_round` | 2026-12-18 |
| 0022.sources | Enemy gear from issue, the black market and horror kit | Not built | none | none | 2026-12-18 |
| 0022.verbs | Each gear step adds a verb, not a damage tier | Not built | none | none | 2026-12-18 |
| 0022.procure | Agency gear by licence, trade or capture, each with its cost | Not built | none | none | 2026-12-18 |

## Turns and perception

[Decisions and context](../decisions/README.md#turns-and-perception)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0003.ap | A unit spends AP on each action, and fresh AP each turn | Built | `battle.rs` | `attacking_an_adjacent_enemy_costs_ap_and_deals_damage`, `a_unit_cannot_move_once_its_ap_is_spent` | 2026-12-19 |
| 0003.carry | Unspent AP carries over to the next turn, up to a cap | Built | `ap.rs` | `a_round_ends_when_everyone_has_acted_and_a_new_round_begins_with_fresh_ap` | 2026-12-19 |
| 0003.init | Units act in initiative order, the highest first | Built | `battle.rs` | `a_new_battle_starts_with_the_highest_initiative_unit_to_act` | 2026-12-19 |
| 0003.delay | Any unit can delay its turn to act later in the round | Built | `battle.rs` | `a_kill_mid_round_keeps_the_delay_record_of_units_that_already_delayed`, `delay_resumes_the_same_budget_without_a_second_burn_tick` | 2026-12-19 |
| 0003.phase | Civilians and the environment act together in one phase per round | Built | `battle.rs` `start_new_round` | `evacuees_walk_only_in_the_civilian_phase_and_leave_from_the_edge` | 2026-12-19 |
| 0007.los.walls | Walls block sight; the end cells are not checked | Built | `los.rs` | `a_wall_between_blocks_sight` | 2026-12-19 |
| 0007.los.gap | A gap in a wall lets sight through | Built | `los.rs` | `a_gap_in_a_wall_lets_sight_through` | 2026-12-19 |
| 0007.los.corner | Two walls meeting at a corner seal the diagonal | Built | `los.rs` | `two_walls_meeting_at_a_corner_seal_the_diagonal` | 2026-12-19 |
| 0007.los.level | A floor blocks sight between levels; a destroyed floor opens it | Built | `los.rs` | `a_floor_blocks_sight_straight_down_and_a_destroyed_floor_opens_it` | 2026-12-19 |
| 0007.los.props | Props and rubble do not block sight within a level | Built | `los.rs` | `props_and_rubble_do_not_block_sight_within_a_level` | 2026-12-19 |
| 0007.los.symm | Sight is symmetric: a sees b exactly when b sees a | Built | `los.rs` | `open_floor_is_visible_in_every_direction` | 2026-12-19 |
| 0011.ap | AP is stored in quarter-points, so every cost is exact | Built | `ap.rs` `UNITS_PER_AP` | `the_pool_is_kept_in_quarter_points` | 2026-12-19 |
| 0011.diag | A diagonal step costs one and a half AP; a straight step one | Built | `path.rs`, `battle.rs` | `a_straight_step_costs_one_ap_and_a_diagonal_one_and_a_half` | 2026-12-19 |
| 0011.corner | A diagonal step between two walls is refused | Built | `path.rs` | `a_diagonal_between_two_walls_is_refused` | 2026-12-19 |
| 0011.one | A diagonal past only one wall is allowed | Built | `path.rs` | `a_diagonal_past_only_one_wall_is_allowed` | 2026-12-19 |
| 0011.attack | Attacks may go diagonal, and cannot cut a sealed corner | Built | `battle.rs` | `a_diagonal_attack_lands_and_keeps_its_whole_ap_cost`, `a_diagonal_attack_cannot_cut_a_sealed_corner` | 2026-12-19 |
| 0019.facing | Front arc of five directions drives sight | Built | `fog.rs` `sees_from_facing` | `a_facing_unit_sees_its_front_and_not_its_back` | 2026-12-18 |
| 0019.turn | Turning costs half an AP | Built | `battle.rs` `TURN_UNITS` | `turning_costs_half_an_ap` in `tests/facing.rs` | 2026-12-18 |
| 0013.sight | A unit sees cells in line of sight within SIGHT_RADIUS on one level | Built | `fog.rs` `sees` | `a_unit_sees_an_open_cell_within_the_radius_and_not_beyond` | 2026-12-18 |
| 0013.walls | A wall blocks sight to what is behind it | Built | `los.rs` `has_line_of_sight` | `a_wall_blocks_sight_to_what_is_behind_it` | 2026-12-18 |
| 0013.squad | The squad's view is the union of its units' sight | Built | `fog.rs` `squad_view` | `an_enemy_out_of_sight_is_not_in_the_squad_view` | 2026-12-18 |
| 0013.memory | A seen-before cell stays remembered, terrain drawn as last seen | Built | `game/src/fog.rs` | `unseen_destruction_keeps_the_last_observed_wall_until_rediscovery` | 2026-12-18 |
| 0013.hide | A remembered cell shows no unit or civilian, only its terrain | Built | `game/src/fog.rs` | `a_remembered_cell_hides_units_and_civilians_but_keeps_its_terrain` | 2026-12-18 |
| 0013.lastseen | The last-known position of a unit is not shown | Not built | none | none | 2026-12-18 |
| 0013.enemy | An enemy with no sight or lead does not pursue a hidden soldier | Built | `enemy_ai.rs` `nearest_enemy` | `an_enemy_that_sees_no_one_does_not_approach` | 2026-12-18 |
| 0013.share | Nearby patrols exchange current sightings under ADR 0038 | Built | `battle/awareness.rs` | `a_shared_sighting_expires_without_tracking_the_hidden_scout` | 2026-12-20 |
| 0014.wander | A shopper wanders near its home cell, never beyond its routine radius | Built | `civilians.rs`, `routines.rs` | `a_shopper_never_wanders_beyond_its_routine_radius`, `a_shopper_does_wander_at_all` | 2026-12-19 |
| 0014.floor | A shopper steps only onto floor, never into a wall | Built | `civilians.rs` | `a_shopper_only_steps_onto_floor_and_never_into_a_wall` | 2026-12-19 |
| 0014.patrol | A patrolling enemy walks its beat one step a turn, and reverses at the end | Built | `enemy_ai.rs` | `a_patrolling_enemy_walks_its_beat_one_step_a_turn`, `a_patrol_reverses_at_the_end_of_its_beat` | 2026-12-19 |
| 0014.passers | Passers-by without a home cell keep their behaviour; route-walking is later | Not built | none | none | 2026-12-19 |
| 0009.burn | Burning: BURN_DAMAGE a turn for BURN_TURNS turns; a new burn refreshes it | Built | `battle.rs` `Status::Burning` | `a_burn_can_kill_and_then_the_battle_is_decided` | 2026-12-19 |
| 0009.knock | A knocked-down unit skips its turns and stands up after its fixed count | Built | `battle.rs` `KnockedDown` | `a_knocked_down_unit_skips_its_turn`, `a_knocked_down_unit_stands_up_after_its_fixed_skipped_turns` | 2026-12-19 |
| 0009.prone | Automatically spend 1 AP once to stand on the unit’s turn when affordable | Built | `battle.rs`, `battle/terrain.rs` | `a_vatborn_punch_flings_one_cell_and_charges_one_ap_once`, `an_unaffordable_stand_waits_for_fresh_ap_and_preserves_the_half_point` | 2026-12-21 |
| 0009.stack | A burn ticks on a unit that is also knocked down | Built | `battle.rs` | `a_burn_ticks_on_a_unit_that_is_also_knocked_down` | 2026-12-19 |

## Combat and civilians

[Decisions and context](../decisions/README.md#combat-and-civilians)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0023.1 | Hit chance from accuracy, range, cover, watch and height, kept 5..=95 | Built | `ranged.rs` `hit_chance` | `the_adr_worked_examples_match_exactly` | 2026-12-18 |
| 0023.2 | The best intersecting part protects one or more of five samples | Built | `ranged.rs` | `exposure_depends_on_the_intersected_samples` | 2026-12-19 |
| 0023.2b | Height does not cancel cover | Built | `ranged.rs` `cover_source` | `height_does_not_cancel_cover` | 2026-12-18 |
| 0023.3 | A covered miss hits the previewed part | Built | `battle.rs` | `seeded_misses_burst_the_main_and_replay_both_owners_in_the_debrief` | 2026-12-19 |
| 0023.3b | Uncovered misses hit the first contact including friends and civilians | Built | `ranged.rs`, `replay.rs` | `open_miss_traces_the_first_contact_and_can_hit_either_side`, `a_stray_can_injure_a_civilian_or_burst_the_previewed_main` | 2026-12-19 |
| 0023.4 | Direct map shots roll once and old journals keep automatic hits | Built | `battle.rs` | `direct_terrain_roll_is_recorded_and_legacy_shots_remain_certain`, `direct_shots_require_a_visible_in_range_part_and_ap` | 2026-12-20 |
| 0023.5 | Guard prepays one reaction to a visible enemy step in range | Built | `battle.rs`, `ranged.rs` | `watch_prepays_once_and_fires_on_the_first_enemy_step_only`, `blocked_or_distant_steps_keep_watch_and_draw_nothing` | 2026-12-20 |
| 0023.5b | Resolve reactions in initiative order and replay misses | Built | `battle.rs`, `replay.rs` | `multiple_watchers_resolve_in_initiative_order_and_stop_on_death`, `watch_miss_uses_the_post_step_stray_path_and_replays` | 2026-12-20 |
| 0023.5c | An unused watch expires without refund | Built | `battle.rs` | `unused_watch_expires_without_refund_and_a_knockdown_cancels_it` | 2026-12-20 |
| 0023.6 | Shots cost one per round and a blast raises the total to two | Built | `replay.rs` | `many_shots_in_one_round_count_once` | 2026-12-19 |
| 0023.6b | Gunfire makes no witness | Built | `battle.rs` horror notice | `ordinary_gunfire_makes_no_witness` | 2026-12-18 |
| 0023.7 | Prototype weapons (carbine, pistol) | Built | `ranged.rs` `CARBINE` | `weapon_is_a_plain_value` | 2026-12-18 |
| 0040.stoker | Two observers expose the organ and shutdown stops regeneration and steam | Built | `battle/stoker.rs` | `two_views_expose_the_organ_and_only_a_direct_aimed_hit_disables_it`, `flooding_cools_the_stoker_and_steam_clears_between_pulses` | 2026-12-20 |
| 0040.study | Standalone discovery and shutdown survive tactical replay | Built | `playtest.rs`, `battle_view/hud.rs` | `stoker_replay_reproduces_discovery_and_shutdown`, `stoker_study_shows_discovery_and_records_the_same_encounter_after_restart` | 2026-12-20 |
| 0040.lab | Replay recovered tissue, the HQ order and the next Stoker dispatch | Built | `saves.rs`, `playtest.rs` | `laboratory_order_survives_reload_and_briefs_the_next_dispatch` | 2026-12-20 |
| 0040.trace | Report the obstruction nearest the viewer | Built | `los.rs` | `sight_reports_the_first_obstruction_from_each_end` | 2026-12-19 |
| 0040.selection | Compare target-specific modes and confirm one order with either input method | Built | `battle_view/hud/menu.rs`, `battle_view/terrain.rs` | `cycling_targets_and_modes_costs_nothing_until_confirmed`, `pointer_and_keyboard_share_the_target_panel_and_confirm_once`, `previously_selected_mode_needs_a_fresh_click_before_confirmation`, `unaffordable_choice_stays_open_and_respects_remapped_keys`, `enemy_selection_is_invalidated_when_the_mission_is_replaced` | 2026-12-20 |
| 0040.aim | Distinguish blocked, squad-only and covered shots | Built | `battle_view/targeting.rs` | `targeting_distinguishes_squad_sight_cover_and_obstruction` | 2026-12-19 |
| 0040.move | Preview available shots from a destination | Built | `battle_view/targeting.rs` | `destination_sight_uses_arrival_facing_budget_and_current_knowledge` | 2026-12-19 |
| 0040.brace | Wall brace follows the current map | Built | `battle_view/targeting.rs` | `wall_brace_follows_the_grid_without_a_cover_command` | 2026-12-19 |
| 0040.fog | Only visible stray contacts show in the forecast, log and tracer | Built | `battle_view/targeting.rs`, `battle_view/feedback.rs` | `a_stray_in_fog_stays_out_of_the_forecast_log_and_tracer` | 2026-12-19 |
| 0040.effects | Preview surface changes, damage and scrutiny on observed terrain | Built | `battle_view/targeting.rs`, `grid.rs` | `map_preview_marks_the_same_flood_as_the_command_and_preserves_fog`, `shooting_a_prop_forecasts_only_observed_chain_reactions` | 2026-12-19 |
| 0040.journal | Old and new shots retain their own resolution rules | Built | `playtest.rs`, `replay.rs` | `original_and_new_shots_round_trip_in_one_journal`, `legacy_shots_keep_their_old_cover_and_single_draw` | 2026-12-19 |
| 0040.modes | Quick, Standard and Aimed use the previewed cost and chance | Built | `ranged.rs`, `battle.rs` | `mode_previews_match_exact_spend_roll_and_replay`, `refused_modes_and_watch_preserve_budget_turn_and_rolls` | 2026-12-20 |
| 0040.controls | Select modes freely and use Guard to end the activation | Built | `battle_view/hud.rs` | `mode_switches_are_free_and_watch_ends_the_activation`, `district_keys_only_select_shot_modes_after_dispatch`, `cycling_targets_and_modes_costs_nothing_until_confirmed` | 2026-12-20 |
| 0040.playback | Each reaction waits for the triggering step and shows successive HP | Built | `battle_view/feedback.rs` | `two_guard_reactions_use_the_arrival_cell_and_successive_health` | 2026-12-20 |
| 0008.evacuate | Evacuating costs 1 AP from an adjacent squad unit; enemies cannot order it | Built | `battle.rs` evacuate; `civilians.rs` | `evacuating_costs_ap_and_needs_an_adjacent_squad_unit`, `enemies_cannot_order_an_evacuation` | 2026-12-18 |
| 0008.steps | An evacuee walks at most CIVILIAN_STEPS tiles a round toward an edge | Built | `civilians.rs` | `an_evacuee_walks_at_most_civilian_steps_tiles_a_round` | 2026-12-18 |
| 0008.route | An evacuee routes around walls and leaves from an edge tile | Built | `civilians.rs` | `an_evacuee_routes_around_a_wall`, `evacuees_walk_only_in_the_civilian_phase_and_leave_from_the_edge` | 2026-12-18 |
| 0008.witness | Only a horror makes a witness; ordinary gunfire never does | Built | `civilians.rs` | `ordinary_gunfire_makes_no_witness`, `a_civilian_who_can_see_an_enemy_becomes_a_witness` | 2026-12-18 |
| 0008.range | Witnesses see only within SIGHT_RADIUS | Built | `civilians.rs` | `an_enemy_beyond_sight_range_makes_no_witness` | 2026-12-18 |
| 0008.flee | A witness flees to the nearest exit | Built | `civilians.rs` | `a_civilian_who_sees_a_horror_flees_to_an_exit` | 2026-12-18 |
| 0008.hazard | A civilian near fire, flood or electrified water flees to an exit | Built | `civilians.rs`, `fleeing.rs` | `a_civilian_near_fire_flees_to_an_exit_and_leaves`, `fleeing_civilians_route_around_hazards` | 2026-12-18 |
| 0008.damage | Fire damages civilians and live water stops movement | Built | `civilians/health.rs` | `fire_and_live_water_affect_only_current_dispatches`, `fire_shortens_the_displayed_rescue_deadline_and_first_aid_puts_out_burning` | 2026-12-21 |
| 0008.civhp | Strays, impacts and blasts damage civilian HP | Built | `civilians/health.rs` | `a_stray_can_injure_a_civilian_or_burst_the_previewed_main`, `civilian_shove_alone_is_harmless_and_a_slam_counts_once`, `a_blast_hurts_every_unit_and_civilian_in_it_and_counts_as_gunfire` | 2026-12-21 |
| 0025.1 | Violence and noise make civilians afraid | Built | `civilians.rs` `Fleeing`, `battle.rs` `noise_of` | `a_hit_that_breaks_nothing_still_frightens_who_sees_it`, `a_shot_is_heard_eight_tiles_from_the_shooter` | 2026-12-18 |
| 0025.3 | Being afraid makes civilians flee and panic spreads | Built | `civilians.rs` | `a_frightened_civilian_runs_for_the_exit_away_from_the_danger`, `panic_spreads_one_ring_per_round_within_its_radius` | 2026-12-21 |
| 0025.exit | Keep a reachable exit and replace a blocked one on current deployments | Built | `civilians.rs`, `replay.rs` | `blocked_exit_is_replaced_and_reopening_it_does_not_reverse_the_route`, `stalled_dispatches_finish_with_fog_and_real_enemy_turns` | 2026-12-21 |
| 0025.legacy | Earlier recordings and in-progress missions retain stepwise exit selection | Built | `playtest.rs`, `city.rs` | `old_active_slot_and_recording_retain_stepwise_exit_choices` | 2026-12-21 |
| 0028.window | Down Windows cannot witness or turn until awake | Built | `civilians.rs` | `down_window_cannot_witness_or_turn_while_unconscious` | 2026-12-21 |
| 0028.rescue | A lost subject or too few survivors fails a contract. East Ward permits extraction | Built | `objectives.rs` | `lost_staff_or_too_few_survivors_ends_the_contract`, `nurse_death_keeps_extraction_open_and_prevents_a_rescue_win` | 2026-12-21 |
| 0028.replay | HP and timers are hashed and previous dispatches keep their rules | Built | `civilians/encoding.rs, playtest.rs` | `equal_ticks_with_different_civilian_health_have_distinct_hashes`, `pre_health_studies_and_trials_keep_their_injury_rules_on_load` | 2026-12-21 |
| 0028.horror | Human opposition and gunfire can scare without creating witnesses | Built | `battle.rs` | `ordinary_gunfire_makes_no_witness` | 2026-12-19 |
| 0028.harm | One worst harm row per person, press double, host standing loss on death | Built | `results.rs` | `civilian_bleedout_replays_and_replaces_the_injury_bill`, `fatal_impact_replaces_injury_and_press_deaths_cost_double` | 2026-12-21 |
| 0028.civhp | Civilians bleed for three phases, can be stabilised and wake at one HP | Built | `battle/casualties.rs` | `first_aid_costs_two_and_the_nurse_can_escape_only_after_waking`, `click_and_tile_menu_offer_the_same_civilian_first_aid` | 2026-12-21 |
| 0028.hunt | Enemies hear noise and turn to face it | Built | `battle/awareness.rs` | `noise_is_a_place_and_turns_the_listener_once` | 2026-12-20 |
| 0028.fleeing | Every 2 civilians who flee off the map add one scrutiny | Not built | none | none | 2026-12-19 |
| 0028.hazard | Civilians caught in a hazard leave by the shortest way out | Not built | none | none | 2026-12-19 |
| 0028.order | One fixed order for the end of a round | Not built | `battle.rs` `start_new_round` runs some phases, but no test pins the order | none | 2026-12-19 |

Note on 0025.1: violence seen (a hit, even one that breaks nothing) and noise heard (crashes, shots, explosions) both frighten civilians, each with its own test. Built 2026-12-19 when ADR 0025 was amended.

## Maps and terrain

[Decisions and context](../decisions/README.md#maps-and-terrain)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0032.retries | Use the fixed fallback after eight unsuccessful variants | Built | `assembly.rs` | `retries_are_bounded_and_then_use_the_original_plan` | 2026-12-19 |
| 0032.scale | Section scale covers 24 × 24 cells and one to five playable levels by area and wing | Built | `sites.rs`, `venues/galleries.rs` | `every_address_round_trips_and_all_mission_occupants_can_reach_an_exit` | 2026-12-19 |
| 0032.fixture | Pump Street kept as a regression fixture with its golden replay | Built | `prototype_map.rs`, `tests/snapshots/` | `golden_prototype_water_main_burst` | 2026-12-19 |
| 0032.hierarchy | Campaign hierarchy: district, neighbourhood, property, floor range, section | Built | Fixed addresses in `sites.rs` | `every_address_round_trips_and_all_mission_occupants_can_reach_an_exit` | 2026-12-19 |
| 0032.pieces | Section plans with typed room slots and fitting sockets | Built | `assembly.rs` | `every_assembled_section_and_fixed_fallback_serves_all_contracts` | 2026-12-19 |
| 0032.assembly | Four connected slots per section across six room families | Built | `assembly.rs` | `campaign_seed_changes_structure_for_every_room_family` | 2026-12-19 |
| 0032.address | Stable site and campaign selection independent of tactical rolls | Built | `assembly.rs` | `every_assembled_section_and_fixed_fallback_serves_all_contracts` | 2026-12-19 |
| 0032.contracts | Objective contracts: rescue, investigation, containment, infiltration, evacuation, combat | Built | Fixed contracts in `objectives.rs` | `every_section_can_host_each_objective_and_a_visiting_team` | 2026-12-19 |
| 0032.politics | Host, tenant, public and utility roles bound separately | Partly | `venues.rs` assigns hosts and utilities. Independent tenant selection remains open | `district_services_and_crowds_follow_the_address` | 2026-12-19 |
| 0032.validate | Patrol sight, dry routes, ports and contract checks across all six kits | Built | `assembly.rs` | `every_assembled_section_and_fixed_fallback_serves_all_contracts` | 2026-12-19 |
| 0032.replay | Versioned rooms, orientations, socket choices and controls | Built | `playtest.rs` | `recorded_rooms_and_console_use_survive_replay_and_reject_piece_changes` | 2026-12-19 |
| 0034.orchard | Orchard Row records and replays a three-person evacuation outside the campaign | Built | `playtest.rs` | `orchard_evacuation_replays_and_restarts_on_the_platform` | 2026-12-21 |
| 0034.orchard-routes | Each stair independently connects both public exits to the service exit on dry ground | Built | `orchard.rs` | `both_stairs_reach_the_service_exit_on_dry_ground_without_the_lift` | 2026-12-21 |
| 0034.orchard-steam | The gallery vent screens the lift queue across floors | Built | `orchard.rs` | `steam_delays_the_sighting_and_can_be_renewed_after_riding_the_lift` | 2026-12-21 |
| 0034.orchard-queue | Early evacuation can prevent a Window turning | Built | `orchard.rs` | `clearing_the_queue_before_the_steam_lifts_prevents_a_turn` | 2026-12-21 |
| 0034.models | Match wear and debris to the displayed furnishing | Built | `visual.rs`, `destruction.rs` | `a_broken_sofa_leaves_timber_and_no_market_stall_debris` | 2026-12-19 |
| 0034.attachments | Furniture attachments fit the common worktop footprint | Built | `fittings/work.rs` | `every_attachment_meets_the_worktop_and_fits_on_both_bases` | 2026-12-19 |
| 0034.clearance | Both wings clear the tall squad profile beneath the deck and have matching stair flights | Built | `view.rs`, `vertical.rs` | `all_sections_clear_the_tallest_agent_and_fit_their_stairs` | 2026-12-19 |
| 0034.climb | Spiral stair travel and straight lift travel at every height | Built | `models/motion.rs` | `stair_travel_follows_the_same_flight_in_reverse_and_lifts_stay_centred` | 2026-12-19 |
| 0034.cutaway | Overhead cuts track rotation, preserve fog and yield to explicit floor selection | Built | `cutaway.rs`, `fog.rs` | `automatic_cut_tracks_the_camera_and_restores_the_deck_without_changing_sight` | 2026-12-19 |
| 0034.decks | Automatic cuts follow agents between stacked decks | Built | `cutaway.rs` | `automatic_cut_clears_multiple_decks_above_an_upper_agent` | 2026-12-19 |
| 0034.cursor | Navigate tiles, open actions and finish a replayable mission using the keyboard | Built | `battle_view/hud/menu/navigation.rs` | `keyboard_cursor_operates_a_fixture_and_evacuates_without_revealing_hidden_targets`, `keyboard_only_mission_walks_finishes_and_replays` | 2026-12-20 |
| 0034.bindings | Remap controls from the mission menu and save only valid overrides | Built | `controls.rs`, `keycap.rs`, `battle_view/hud/menu.rs` | `bindings_round_trip_conflicts_are_atomic_and_reset_persists`, `keyboard_only_rebinding_controls_the_cursor_and_target_cycle`, `changing_a_binding_in_the_menu_changes_the_hud_and_actual_input`, `city_and_trial_shortcuts_use_live_bindings_even_for_literal_brackets`, `keycaps_follow_button_hover_and_either_modifier_unless_disabled`, `each_context_has_unique_defaults_and_every_screen_uses_registered_keycaps` | 2026-12-23 |
| 0034.picking | Pick visible floor planes through a cut | Built | `battle_view.rs` | `oblique_picking_uses_the_deck_height_and_skips_cut_tiles` | 2026-12-19 |
| 0034.layout | Reject incompatible journals before writing | Built | `saves.rs` | `incompatible_layout_stops_campaign_restore_before_autosave` | 2026-12-19 |
| 0034.furnishings | Area stories, clinical and factory stations, intact controls and exposed utilities across both wings | Built | `fittings.rs` | `every_section_preserves_its_story_workplaces_and_utilities` | 2026-12-19 |
| 0034.rooms | Read furniture templates from the recorded room slots in either wing | Built | `assembly.rs`, `grid.rs` | `room_lookup_matches_the_recorded_slots_in_both_wings` | 2026-12-19 |
| 0034.clues | Entrance objects and objective details | Built | `traces.rs` | `each_study_has_a_desk_and_a_second_trace_at_the_dispatch_site` | 2026-12-19 |
| 0034.work | Respond to available controls and property damage | Built | `factions.rs` | `engineers_use_a_working_console_and_auditors_redirect_to_rubble` | 2026-12-19 |
| 0034.teams | Visitors react to evacuation orders | Built | `factions.rs` | `outside_crews_choose_work_and_respect_player_evacuation_orders` | 2026-12-19 |
| 0034.vent | Steam obscures sight until it expires | Built | `grid/fixtures.rs` | `vent_uses_normal_steam_sight_and_expiry_and_breaks_with_its_prop` | 2026-12-19 |
| 0034.lift | Check landing occupancy and action points | Built | `battle.rs` | `lift_checks_both_ends_and_charges_only_for_success` | 2026-12-19 |
| 0034.shutter | Local or remote opening without damage | Built | `grid/fixtures.rs` | `shutter_or_console_opens_same_passage_without_collateral` | 2026-12-19 |
| 0034.vertical | Cross floors from the current stair or lift | Built | `battle_view.rs` | `crossing_unseen_stairs_and_lifts_follows_the_agent_both_ways` | 2026-12-19 |
| 0034.focus | Objective focus switches floors without revealing terrain | Built | `battle_view/hud.rs` | `objective_focus_cycles_levels_without_revealing_terrain` | 2026-12-19 |
| 0034.runs | Scripted runs and idle controls replay exactly | Built | `section_runs.rs` | `complete_dispatches_replay_through_their_outcomes` | 2026-12-19 |
| 0034.routes | Five circulation plans with distinct entries, decks, patrols and evidence, stable on revisit | Built | `venues.rs`, `objectives.rs` | `five_sections_have_distinct_entrances_upper_routes_and_evidence_pairs` | 2026-12-19 |
| 0034.playtest | Launch and replay seven standalone cases outside the campaign | Built | `playtest.rs` | `standalone_sections_launch_and_replay_without_a_campaign` | 2026-12-19 |
| 0034.dispatch | Crews have agendas, limited availability and political effects | Built | `factions.rs` | `outside_crews_follow_their_interests_and_act_without_dispatch` | 2026-12-19 |
| 0034.sections | Each objective has valid targets with visiting staff | Built | `venues.rs` | `every_section_can_host_each_objective_and_a_visiting_team` | 2026-12-19 |
| 0034.evidence | Two evidence sites | Built | `objectives.rs` | `investigate_two_distinct_sites_without_clearing_the_battle` | 2026-12-19 |
| 0034.seal | Two consecutive round ends | Built | `battle.rs` | `hold_requires_consecutive_rounds` | 2026-12-19 |
| 0034.courier | Return to the exit after visiting the terminal | Built | `objectives.rs` | `infiltration_requires_the_courier_to_return` | 2026-12-19 |
| 0034.people | Specific rescue and group evacuation | Built | `objectives.rs` | `rescuing_the_designated_person_and_evacuating_three_are_different` | 2026-12-19 |
| 0034.save | Restore a live case, restart and debrief | Built | `saves.rs` | `reopening_restores_city_then_a_live_mission_and_a_debrief` | 2026-12-19 |
| 0034.seed | Each new campaign has its own seed, stored in the save. Earlier saves keep the fixed one | Built | `saves.rs`, `city/opening.rs` | `each_new_campaign_keeps_its_own_seed_in_the_save`, `saves_from_before_campaign_seeds_keep_the_original_one`, `the_opening_is_authored_and_the_seed_varies_what_follows`, `the_first_campaign_slot_opens_the_documented_campaign` | 2026-12-22 |
| 0034.resume | Finish a partially completed objective after loading | Built | `saves.rs` | `containment_can_finish_after_reopening_halfway_through_the_hold` | 2026-12-19 |
| 0004.grid | The map is a 3D grid of parts: floors, walls, props, each with HP and material | Built | `grid.rs` | `a_destroyed_wall_becomes_rubble_and_opens_the_way` | 2026-12-19 |
| 0004.rubble | A destroyed part becomes rubble, which is standable and cannot be targeted again | Built | `grid.rs` | `rubble_cannot_be_targeted_again` | 2026-12-19 |
| 0004.collapse | Unsupported floors collapse by rule, not physics | Not built | none: no collapse rule in code | none | 2026-12-19 |
| 0004.target | Any part can be targeted directly | Built | `battle.rs` `AttackPart` | `only_the_active_unit_can_attack_a_part` | 2026-12-19 |
| 0004.authority | The grid is the authoritative state, read and written by the rules | Built | `replay.rs`, `grid.rs` | `a_battle_takes_its_map_from_the_state_that_owns_it` | 2026-12-19 |
| 0010.fire | Fire damages flammable parts in its cell and the four beside it, once per round | Built | `grid/surfaces.rs` | `a_gas_line_lights_its_cell_and_neighbours_and_boils_water_to_steam` | 2026-12-18 |
| 0010.water | A cut power conduit electrifies only the connected water | Built | `grid/surfaces.rs` | `a_cut_power_conduit_electrifies_the_connected_water_only` | 2026-12-18 |
| 0010.steam | Water boiled by fire becomes steam, which blocks sight | Built | `grid/surfaces.rs`, `los.rs` | `steam_blocks_sight_through_it_and_out_of_it_but_not_between_neighbours` | 2026-12-18 |
| 0010.timed | Timed surfaces run out in the environment phase | Built | `grid/surfaces.rs` | `timed_surfaces_run_out_in_the_environment_phase` | 2026-12-18 |
| 0010.oil | Oil, foam and gas leaks (the 2026-12-17 amendment) | Not built | none: proposed after the prototype | none | 2026-12-18 |
| 0026.tanks | Gas and water tanks are props that hold a stored system, placed only as props | Built | `grid.rs` `TANK_HP`, `GasTank`, `WaterTank` | `a_tank_can_only_be_a_prop` | 2026-12-19 |
| 0026.blast | A gas tank's blast burns two steps out; walls shield and crack | Built | `grid/blast.rs` | `a_gas_tank_blast_burns_two_steps_and_walls_shield_and_crack` | 2026-12-19 |
| 0026.chain | A blast sets off a gas line and another tank in one go | Built | `grid/blast.rs` | `a_blast_sets_off_a_gas_line_and_another_tank_in_one_go` | 2026-12-19 |
| 0026.cookoff | Fire beside a gas tank cooks it off on the second round | Built | `grid/surfaces.rs` | `fire_beside_a_gas_tank_cooks_it_off_on_the_second_round` | 2026-12-19 |
| 0026.flood | A water tank floods three steps without a blast | Built | `grid/blast.rs` | `a_water_tank_floods_three_steps_without_a_blast` | 2026-12-19 |
| 0026.roof | A rooftop water tank floods only the roof | Built | `grid/blast.rs` | `a_rooftop_water_tank_floods_only_the_roof` | 2026-12-19 |
| 0026.units | A blast affects occupants and sets the noise charge to two | Built | `battle.rs` | `a_blast_hurts_every_unit_and_civilian_in_it_and_counts_as_gunfire` | 2026-12-19 |
| 0026.leak | Damaged gas containers leak gas for a few rounds (the 2026-12-17 amendment) | Not built | none | none | 2026-12-19 |
| 0026.oil | Oil tanks, barrels, spills and fiery attacks (the 2026-12-17 amendment) | Not built | none | none | 2026-12-19 |
| 0036.1 | Operable doors, locks, valves, hydrants, hatches and loads | Built | `grid/terrain.rs`, `battle/terrain.rs` | `doors_curtains_and_locks_control_sight_and_routes`, `breaker_clears_charge_and_only_the_first_outage_counts`, `a_mount_releases_once_whether_operated_or_broken` | 2026-12-20 |
| 0036.2 | Shove, collisions, Guard and ordered blast displacement | Built | `battle/terrain.rs` | `a_guard_fires_once_at_the_shoved_unit`, `blast_order_is_spatial_for_every_roster_order`, `slams_break_glass_and_stop_at_a_solid_wall` | 2026-12-20 |
| 0036.3 | Drops, pools, landing search and falling objects | Built | `battle/terrain.rs` | `one_level_drop_and_permanent_water_each_absorb_one_storey`, `a_falling_barrel_bursts_below_without_knockback`, `falls_never_overlap_or_land_in_walls`, `a_falling_cart_breaks_a_fragile_obstacle_or_leaves_an_invalid_landing_untouched`, `district_flooding_changes_neither_masonry_nor_installed_controls` | 2026-12-20 |
| 0036.height | Adjusted height determines fall damage and whether a survivor lands safely, prone or knocked down | Built | `battle/terrain.rs` | `a_fling_over_the_edge_stops_at_the_landing_and_uses_effective_height`, `a_short_drop_pays_to_stand_and_keeps_the_turn_while_a_long_drop_ends_it` | 2026-12-21 |
| 0036.resistance | Natural weight and heavy armour reduce displacement by one tile without stacking or reducing damage | Built | `battle/terrain.rs` | `heavy_armour_and_natural_weight_resist_punches_without_stacking`, `resistance_refuses_a_shove_and_absorbs_blast_movement_but_not_damage` | 2026-12-21 |
| 0036.4 | Rails stop forced movement until broken | Built | `grid/terrain.rs` | `a_second_slam_breaks_the_rail_and_the_fall_costs_two_levels`, `railed_shot_has_a_roll_but_an_adjacent_strike_does_not` | 2026-12-20 |
| 0036.layout | Replay selects the recorded fixture layout | Built | `playtest.rs` | `layout_version_selects_the_original_grid_for_replay` | 2026-12-20 |
| 0036.controls-extra | Screens, shelves, bridges, drains and evacuation terminals | Built | `battle/terrain.rs` | `rolling_shelves_and_address_terminals_open_an_evacuation_route`, `folding_deck_refuses_an_occupant_and_recovers_the_same_slab`, `a_drain_clears_the_spill_but_preserves_the_basin`, `doors_curtains_and_locks_control_sight_and_routes` | 2026-12-20 |
| 0036.harm | Harm to a shoved civilian counts as deliberate | Built | `civilians/health.rs` | `civilian_shove_alone_is_harmless_and_a_slam_counts_once` | 2026-12-20 |

## Creatures

[Decisions and context](../decisions/README.md#creatures)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0018.kinds | Enemies have kinds, and creatures are the bulk of fights | Partly | `battle.rs` `UnitKind`: Standard, Silt, Window only | `a_silt_hashes_differently_from_an_ordinary_enemy` | 2026-12-19 |
| 0018.roster | The creature roster: strange kinds with a verb weakness each | Not built | none | none | 2026-12-19 |
| 0018.swarm | Swarms that die fast and act as one group | Not built | none (silt swarm pacing is ADR 0020's) | none | 2026-12-19 |
| 0018.large | Large enemies with weak points | Partly | Stoker in `battle/stoker.rs` | `large_study_breaks_a_narrow_passage_and_replays_as_one_creature` | 2026-12-20 |
| 0018.evidence | Every kind drops evidence for the research web | Partly | Stoker tissue in `city/research.rs` | `stoker_samples_require_a_successful_case_and_a_restored_lab` | 2026-12-20 |
| 0018.sleeper | The sleeper is never fought | Not built | none | none | 2026-12-19 |
| 0020.kind | A unit has a kind, Standard or Silt; existing units are Standard | Built | `battle.rs` `UnitKind` | `a_silt_hashes_differently_from_an_ordinary_enemy` | 2026-12-19 |
| 0020.water | Dry steps cost double. Wet steps and attacks keep their usual cost | Built | `battle/rescue.rs` | `dry_steps_double_the_normal_cost_and_water_restores_speed`, `a_dry_silt_can_still_attack_and_old_recordings_stay_water_bound` | 2026-12-22 |
| 0020.dry | Two dry turns kill a Silt. Skips count, delays do not and reaching water resets the clock | Built | `battle.rs` | `two_dry_activations_kill_only_the_silt_and_delay_does_not_tick`, `crossing_a_pool_or_being_flooded_resets_the_dry_clock`, `skipped_dry_turns_count_and_replay_from_the_same_commands` | 2026-12-22 |
| 0020.live | A Silt in electrified water dies after every accepted command | Built | `silt.rs` | `a_silt_that_steps_into_live_water_dies_and_the_next_turn_starts` | 2026-12-19 |
| 0020.conduit | Cutting a conduit into the water kills every Silt in it | Built | `silt.rs` | `cutting_a_conduit_into_the_water_kills_every_silt_in_it` | 2026-12-19 |
| 0020.fragile | Silt has SILT_HP, one ordinary attack's damage: one hit kills it | Built | `silt.rs` `SILT_HP` | `one_ordinary_hit_kills_a_silt` | 2026-12-19 |
| 0020.ai | Silt take wet detours, pursue across dry ground and return to water | Built | `enemy_ai.rs` | `silt_pursue_on_land_then_return_to_water_before_drying_out`, `silt_choose_a_wet_detour_over_the_dry_shortcut` | 2026-12-22 |
| 0020.spawn | Silt rise from flooded cells (spawning) | Not built | none | none | 2026-12-19 |
| 0020.swarm | Swarms resolve their turns as one group | Not built | none | none | 2026-12-19 |
| 0021.hidden | A civilian has a nature (Human or Window); the view does not show it | Built | `windows.rs` | `a_hidden_window_hashes_differently_from_a_person` | 2026-12-18 |
| 0021.turn | A witnessing Window turns into an enemy at the end of the round | Built | `windows.rs` `turned` | `a_window_that_witnesses_turns_into_an_enemy_at_the_end_of_the_round` | 2026-12-18 |
| 0021.turn2 | A Window that sees nothing stays a civilian; an ordinary witness never turns | Built | `windows.rs` | `a_window_that_sees_nothing_stays_a_civilian`, `an_ordinary_witness_never_turns` | 2026-12-18 |
| 0021.shared | A living Window that sees a squad unit shares that sight with every enemy | Built | `windows.rs` `window_sees` | `what_a_window_sees_every_enemy_knows` | 2026-12-18 |
| 0021.hash | A Window's nature is hashed only for Windows | Built | `replay.rs` | `a_hidden_window_hashes_differently_from_a_person` | 2026-12-18 |
| 0041.placement | The Stoker fits a 2×2 square without displacing other occupants | Built | `battle/footprint.rs` | `new_dispatches_fit_the_large_stoker_across_campaign_sections` | 2026-12-20 |
| 0041.movement | The whole leading edge must fit, with detours and wall breaking on pursuit | Built | `enemy_ai/large.rs`, `battle/footprint.rs` | `a_wide_detour_preserves_walls_and_charges_for_the_rubble_edge`, `large_study_breaks_a_narrow_passage_and_replays_as_one_creature` | 2026-12-20 |
| 0041.contact | All four cells share contact, body and health | Built | `battle/footprint.rs`, `ranged.rs` | `a_visible_edge_is_one_contact_even_with_a_hidden_anchor`, `far_corner_blocks_steps_resists_shoves_and_allows_melee`, `one_blast_one_body_and_water_under_any_corner_cools_it`, `one_step_across_two_visible_cells_triggers_one_reaction` | 2026-12-20 |
| 0041.replay | Size survives selection, restart, campaign reload and replay | Built | `playtest.rs`, `saves.rs` | `large_stoker_is_one_selectable_contact_and_restarts_at_full_size`, `laboratory_order_survives_reload_and_briefs_the_next_dispatch` | 2026-12-20 |
| 0046.plate | A Bulwark’s front plate turns with its 2×2 body, preventing frontal melee damage | Built | `battle/bulwark.rs`, `battle.rs` | `bulwark_plate_stops_melee_before_damage_and_flank_bypasses_it`, `bulwark_plate_turns_with_the_body_and_has_no_seam` | 2026-12-21 |
| 0046.ranged | Only Bulwark plating stops frontal hits in every shot mode, on Guard and from strays | Built | `battle/bulwark.rs`, `ranged.rs`, `battle.rs` | `all_bulwark_shot_previews_match_damage_on_both_sides`, `bulwark_guard_uses_the_facing_after_the_step`, `a_stray_reaching_a_bulwark_checks_its_own_front_plate` | 2026-12-21 |
| 0046.water | Electrified water defeats the graft. Neither flooding alone nor a dry discharge does | Built | `battle.rs` | `flooding_then_charging_a_bulwark_corner_costs_amarant_once_and_replays`, `a_dry_conduit_does_not_disable_a_bulwark` | 2026-12-21 |
| 0046.loss | One Amarant loss per destroyed body, including ordinary ranged hits from the flank | Built | `battle.rs`, `replay.rs` | `ordinary_hits_on_a_bulwark_use_one_pool_and_one_property_charge`, `flooding_then_charging_a_bulwark_corner_costs_amarant_once_and_replays` | 2026-12-21 |
| 0046.study | The study previews plating, adjacent melee and property loss and replays after restart | Built | `battle_view/hud.rs`, `battle_view/terrain.rs`, `playtest.rs` | `bulwark_study_previews_both_sides_and_preserves_the_recording`, `every_bulwark_corner_offers_the_same_adjacent_melee_action` | 2026-12-21 |
| 0046.breach | One packing bay call from day 10 after the Vatborn case. The only large patrol member has a clear 2×2 footprint and room to move | Built | `city.rs`, `battle/footprint.rs` | `bulwark_waits_for_the_vatborn_case_and_never_repeats`, `packing_bay_fits_one_mobile_bulwark_on_either_dispatch_day` | 2026-12-22 |
| 0046.filing | Ordinary filing after the breach, with one property loss and no specimen. Preserve earlier calls, restart and replay | Built | `city.rs`, `saves.rs`, `playtest.rs` | `clearing_the_breach_charges_one_graft_and_offers_no_vatborn_body`, `bulwark_dispatch_without_u3_restarts_reloads_and_replays` | 2026-12-22 |
| 0046.briefing | Completed U3 links the active packing bay case from Field evidence and reveals the Bulwark’s vulnerabilities before deployment | Built | `city/hud/files/laboratory.rs`, `city/hud/files.rs`, `city/hud/files/squad.rs` | `vatborn_custody_and_research_survive_filing_and_reload`, `bulwark_dispatch_without_u3_restarts_reloads_and_replays` | 2026-12-22 |
| 0047.body | A Vatborn occupies one cell, uses the normal melee roll and incurs one Amarant loss on defeat | Built | `battle/vatborn.rs`, `battle.rs` | `vatborn_approaches_strikes_and_costs_amarant_one_body` | 2026-12-21 |
| 0047.throw | Heavy Punch throws a movable survivor one tile. Barriers and bodies cause different injuries and postures | Built | `battle/terrain.rs`, `battle.rs` | `a_vatborn_punch_flings_one_cell_and_charges_one_ap_once`, `a_vatborn_slam_stops_at_the_wall_and_costs_a_turn`, `a_body_collision_hurts_both_and_leaves_them_prone` | 2026-12-21 |
| 0047.haymaker | A raised fist marks a fixed cell for a two-tile Haymaker. Dodging or knockdown defeats the wind-up | Built | `battle/vatborn.rs`, `enemy_ai.rs` | `stepping_back_forces_a_visible_windup_before_a_two_tile_haymaker`, `a_haymaker_cannot_follow_a_dodge_or_survive_knockdown`, `a_haymaker_warns_for_the_whole_response_and_survives_replay` | 2026-12-21 |
| 0047.preview | Forecast visible landings, time the impact and preserve old recordings | Built | `battle_view/targeting.rs`, `models/motion.rs`, `playtest.rs` | `punch_preview_is_read_only_and_hides_unseen_landings`, `fist_impact_is_a_single_bounded_thud`, `vatborn_recordings_preserve_the_original_landing_rules` | 2026-12-21 |
| 0047.escape | One early Isolation Wing Combat case replaces a patrol member with a Vatborn and excludes the Stoker | Built | `city.rs`, `battle/vatborn.rs` | `v22_waits_keep_existing_calls_before_the_vatborn_escape`, `escape_uses_one_regular_case_and_expires_without_a_body`, `cleared_wing_offers_exactly_one_body_and_the_lab_can_file_u3` | 2026-12-22 |
| 0047.custody | Only a victory offers a body. File once for the recovery fee and standing or retain the sample at a standing cost | Built | `city.rs`, `saves.rs`, `playtest.rs` | `abandoning_the_escape_never_awards_a_specimen`, `cleared_wing_offers_exactly_one_body_and_the_lab_can_file_u3`, `vatborn_custody_and_research_survive_filing_and_reload` | 2026-12-22 |
| 0047.study | The standalone study shows a dragging fist, timed strike, collapse and collateral forecast and replays after restart | Built | `battle_view/creatures/gait/vatborn.rs`, `playtest.rs` | `vatborn_drags_the_loaded_fist_then_strikes_and_recovers`, `creature_deaths_fold_the_limbs_before_despawn`, `vatborn_study_shows_the_cost_and_replays_after_restart` | 2026-12-21 |

## Standalone missions

[Decisions and context](../decisions/README.md#standalone-missions)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0043.departure | Individual extraction, last departure and rescue result | Built | `battle/trial.rs`, `objectives.rs`, `trial.rs` | `east_ward_menu_previews_and_cancels_an_individual_departure`, `four_ward_routes_and_early_departure_replay_through_filing` | 2026-12-21 |
| 0043.custody | The active carrier must pay at the correct station, with one mutually exclusive receipt | Built | `battle/ward.rs`, `battle/trial.rs` | `ward_orders_require_the_carrier_station_and_ap`, `a_lost_carrier_drops_the_open_original_and_the_receipt_survives_defeat` | 2026-12-21 |
| 0043.receipt | A dropped register retains its seal status and the receipt pays even in defeat | Built | `battle/ward.rs`, `city.rs` | `a_lost_carrier_drops_the_open_original_and_the_receipt_survives_defeat` | 2026-12-21 |
| 0043.filing | Visiting reception reveals signatures, the independent copy survives suppression and filing settles once | Built | `trial.rs`, `city.rs`, `playtest.rs` | `four_ward_routes_and_early_departure_replay_through_filing` | 2026-12-21 |
| 0044.confirm | Confirm a departure or abandonment, with open requests and a free cancellation | Built | `battle_view/hud/menu.rs` | `tram_abandonment_requires_confirmation_and_cancel_keeps_the_turn`, `tram_checkpoint_confirms_the_last_exit_without_filing_on_the_same_key` | 2026-12-21 |
| 0044.departures | Stay after three departures, leave individually, or withdraw early | Built | `battle/trial.rs`, `objectives.rs` | `tram_routes_record_independent_receipts_and_resume_through_filing` | 2026-12-21 |
| 0044.deadline | Count actual departures before press admission, even with every exit blocked when the press is due | Built | `battle.rs`, `battle/trial.rs` | `third_departure_precedes_press_admission_even_when_travel_is_over`, `tram_routes_record_independent_receipts_and_resume_through_filing` | 2026-12-21 |
| 0044.offers | Omit unavailable requests and show both available requests in the arcade | Built | `battle/trial.rs`, `trial.rs` | `missing_worker_and_press_at_deployment_remove_their_requests`, `tram_briefing_tracks_the_worker_and_two_offers_without_hospital_orders` | 2026-12-21 |
| 0044.receipts | Pay each issuer once, even if the evacuation fails or press arrives later | Built | `battle/trial.rs`, `city.rs` | `saving_only_the_worker_pays_caisson_even_after_a_failed_evacuation`, `tram_routes_record_independent_receipts_and_resume_through_filing` | 2026-12-21 |
| 0044.playtests | Launch any standalone trial or decision from the city, replay with fog and return without a campaign dispatch | Built | `city.rs`, `playtest/checkpoints.rs`, `battle_view/hud/menu.rs` | `playtest_picker_reaches_each_decision_and_leaves_the_campaign_untouched`, `replaying_a_checkpoint_restores_fog_and_records_a_complete_new_attempt`, `playtest_buttons_cancel_and_launch_without_a_campaign_dispatch` | 2026-12-21 |
| 0044.recordings | Resume only the matching trial, preserve version 9 hospital orders and replay through filing with the original impact and extraction rules | Built | `playtest.rs`, `battle_view.rs` | `four_ward_routes_and_early_departure_replay_through_filing`, `tram_routes_record_independent_receipts_and_resume_through_filing`, `version_18_tram_recordings_keep_their_own_rules_on_replay_resume_and_restart` | 2026-12-21 |
| 0045.desk | Visiting the upper site leaves the private list available for one paid transmission | Built | `battle/trial.rs`, `objectives.rs` | `desk_visit_keeps_the_list_private_until_one_paid_transmission`, `ledger_briefing_shows_both_exclusions_before_transmission` | 2026-12-21 |
| 0045.receipts | Transmission survives failure and excludes the Senate. Only a quiet win without sending pays the Senate | Built | `battle/trial.rs`, `city.rs` | `ledger_filing_preview_and_settlement_agree_for_each_disclosure`, `ledger_routes_settle_only_the_matching_request_and_replay_filing` | 2026-12-21 |
| 0045.filing | Remain after collecting evidence, resume at the desk and replay the final filing, including zero-cost File | Built | `trial.rs`, `playtest.rs` | `ledger_routes_settle_only_the_matching_request_and_replay_filing` | 2026-12-21 |

## Engineering

[Decisions and context](../decisions/README.md#engineering)

| ID | Rule | Status | Code | Test | Checked |
| --- | --- | --- | --- | --- | --- |
| 0005.split | The sim crate has no rendering dependency, checked by the gates | Built | `scripts/check.sh` `cargo tree` check | `golden_replay_of_a_fixed_mission` | 2026-12-19 |
| 0005.lints | Determinism lints: no floats, wall-clock time, unseeded RNG or random hashing in sim | Built | `Cargo.toml`, `clippy.toml` | `golden_replay_of_a_fixed_mission` | 2026-12-19 |
| 0005.golden | Golden replay: seed and command log reproduce the same state | Built | `replay.rs` | `golden_replay_of_a_fixed_mission` | 2026-12-19 |
| 0005.property | Property tests for simulation invariants | Built | `tests/` | `civilians.rs` property tests (e.g. `an_evacuee_walks_at_most_civilian_steps_tiles_a_round`) | 2026-12-19 |
| 0006.owner | One owner per piece of state: the grid lives in SimState only | Built | `replay.rs`, `battle.rs` | `rule_breaking_writes_do_not_compile` (runs the battle_has_no_own_grid case) | 2026-12-19 |
| 0006.types | Rule-carrying fields are private; writes that bypass rules do not compile | Built | `grid.rs`, `replay.rs` | `rule_breaking_writes_do_not_compile` | 2026-12-19 |
| 0006.write | TileGrid::set is restricted to construction | Built | `grid.rs` | `rule_breaking_writes_do_not_compile` (runs the map_set_is_not_public case) | 2026-12-19 |
| 0006.present | Presentation state stays out of sim | Built | `game/src/view.rs` | `rule_breaking_writes_do_not_compile` (the sim has no render dependency) | 2026-12-19 |
