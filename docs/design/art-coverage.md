# Art and animation coverage

[Design guide](README.md) · [Art direction](art-direction.md) · [Rules ledger](implemented.md) · [Entrance review](playtests/entrances.md)

**Built** means the named work appears in play. **Partly** means a shared model, pose or illustration still has to do more than one job. **Not built** includes concept studies. The last column dates the review. The checks catch missing assets and behaviours. Review the captures for readability, contact and silhouette.

| ID | What the player sees and what remains | Status | Source or review | Automated checks | Checked |
| --- | --- | --- | --- | --- | --- |
| art.squad | Six numbered seats. Body proportions and movement follow the soldier on redeployment. Anonymous missions use seat profiles. Numbers are a close detail. Keep the HUD for identification. | Built | [Uniforms](../../crates/game/src/models/gear.rs) · [stance](../../crates/game/src/models/motion/stance.rs) | `every_seat_and_uniform_resolves_to_loaded_parts`, `standard_issue_and_individual_movement_survive_turns_and_restarts` | 2026-12-25 |
| art.outfit | Seven armour choices vary plates and soft kit, and each of the six helmets has its own shape. The medical case, jammer and docked drone identify specialist packs. The suits share a body. | Partly | [Medical case](../../art/sculta/gear/pack-clinic.sculta) · [jammer](../../art/sculta/gear/pack-relay.sculta) | `shipped_glbs_match_the_models_the_game_loads`, `model_geometry_and_texture_payloads_are_unique`, `agents_wear_the_helmet_they_carry_and_change_it_in_the_field` | 2026-12-25 |
| art.fieldgear | Squad figures show five main silhouettes, eight secondary items and thirteen nonempty belt items. Shapes, trim and colours distinguish variants on shared meshes. A used pouch empties and the spare cell moves to the hand during a reload. Small details still need the equipment screen for identification. | Built | [Field kit](../../crates/game/src/battle_view/field_kit.rs) | `every_filled_pouch_has_a_distinct_shape_and_finish`, `reloading_spends_the_visible_cell_without_replacing_the_skeleton`, `the_sidearm_appears_only_for_its_own_shot` | 2026-12-25 |
| art.contact | Bodies lean into the step, recoil after the flash, and settle on landing. The action uses the original contact times. Hand placement remains approximate. | Built | [Stance](../../crates/game/src/models/motion/stance.rs) · [fall](../../crates/game/src/models/fall.rs) | `the_step_peaks_at_contact_and_the_jolt_follows_the_flash`, `the_shoulder_lands_before_the_body_settles`, `melee_waits_for_the_walk_and_the_target_reacts_at_contact` | 2026-12-25 |
| art.motion | Idle, walk, turn, aim, attack, injury and recovery use the shared human rig. | Built | [Locomotion](../../crates/game/src/models/motion.rs) | `a_multi_cell_walk_animates_the_shipped_rig_and_returns_to_idle`, `a_hurt_agent_guards_their_side_until_restart_without_moving_the_marker` | 2026-12-25 |
| art.hands | Standing treatment, first aid, restraints, lifting, carrying, setting down, operating and throwing have timed gestures. Actions share reaches. Hands can stop short of adjacent targets and the timing of a surface effect can precede release. | Partly | [Accepted orders](../../crates/game/src/battle_view/feedback.rs) · [arm poses](../../crates/game/src/models/motion/hands.rs) | `only_accepted_orders_start_a_gesture`, `both_arms_keep_length_while_reaching_and_releasing` | 2026-12-25 |
| art.rescue | Downed civilians curl onto one side with their head close to the lower forearm and one knee drawn forward. Agents and civilians fold over the left shoulder, with their head behind and boots in front. Both hands take hold before the lift. The left palm follows the thighs as the carrier turns and walks. The right hand releases during the hoist and returns to the waist for set-down. Both hands stay engaged until the casualty lands. Contact follows the moving joints and approximates the clothing surface. A civilian’s cross and countdown travel beside the carrier’s arrow, with corner marks at floor level. The Ferrymen’s crate stays in both hands. Conscious escorts walk in front. Check the transitions with the rescue capture below. | Built | [Fall poses](../../scripts/rig-figure.py) · [Shoulder pose](../../crates/game/src/models/motion/passenger.rs) · [crate](../../crates/game/src/battle_view/goods.rs) | `set_down_reverses_the_lift_and_releases_only_at_floor_level`, `the_same_patient_rises_onto_the_shoulder_and_returns_to_the_floor`, `civilian_stays_on_the_shoulder_through_a_turn_and_a_step`, `the_panel_and_the_log_follow_the_crate` | 2026-12-26 |
| art.people | Public, staff, press and patrols have shared figures. Nine employers use three work uniforms with distinct colours. Look for work helmets, sashes and headsets. Service workers inspect their work, office staff nod and field personnel pause to listen. The five hired groups have individual builds, headgear and movement on the shared rig. See the [street comparison](art-direction.md#creatures-and-hired-groups). | Partly | [People](../../crates/game/src/models/people.rs) · [groups](../../art/concepts/armed-groups/README.md) | `an_evacuating_civilian_recolors_its_existing_figure`, `field_staff_wear_their_employers_work_clothes`, `the_same_public_id_gestures_differently_at_work` | 2026-12-25 |
| art.creatures | Silt, Window, Vatborn, Bulwark, Stoker, Borer, Husk and Murmuration have models and movement. Both Stoker sizes share a rig. A killed Husk changes to a second model with the flank open. A Murmuration shows one bird for each hit point it has left. | Built | [Studies](../../art/concepts/creatures/README.md) | `silt_crawl_in_two_beats_lose_gloss_and_recover_in_water`, `a_window_changes_from_the_same_commuter_to_one_moving_eye`, `vatborn_drags_the_loaded_fist_then_strikes_and_recovers`, `creature_scenes_have_four_limbs_and_the_stoker_organ_tracks_discovery_and_shutdown`, `creature_pivot_lifts_feet_and_strike_recovers_to_rest`, `a_murmuration_shows_a_bird_for_each_hit_point_it_has_left`, `shooting_the_last_bird_does_not_bring_the_others_back` | 2026-12-26 |
| art.drafts | Afterimages have a first painting only. Later creatures await selection, models and motion. | Not built | [Act One studies and prompts](../../art/concepts/creatures/README.md#act-one-studies) · [later roster](../../art/catalogue/README.md#designed-not-in-the-game-yet) | — | 2026-12-25 |
| art.sites | Eight new inlays distinguish the lift approaches in both wings. The Reserve keeps its own banking, office and vault floors. | Partly | [Entrance audit](playtests/entrances.md) · [floor meshes](../../crates/game/src/city/fittings/tiles.rs) | `catalogue_has_unique_meshes_and_measured_wear_surfaces`, `every_section_preserves_its_story_workplaces_and_utilities` | 2026-12-25 |
| art.office | VIGIL has its nine-room cutaway. Additional animated occupants are deferred pending a separate visual review. | Partly | [Headquarters](../../art/concepts/README.md) | `the_centre_rooms_follow_the_live_campaign` | 2026-12-25 |
| art.daybook | Every current page has a picture. Fifteen new cuts replace eight stills and seven borrowed subjects. The Borer and the Husk have paintings in place of renders. Thirteen items and the Caisson page have their own paintings. The other items borrow the equipment screen's picture. VIGIL retains its crest. | Built | [Paintings and prompts](../../art/catalogue/README.md#picked-paintings) | `every_page_has_its_own_square_picture_and_no_picture_is_left_over`, `every_stand_in_picture_is_listed_as_still_to_paint` | 2026-12-26 |
| art.places | A case file shows a painting of its place, in the corner opposite the text. Thirteen of thirty kinds of place have one. Small windows leave it out. | Partly | [Places](../../art/catalogue/README.md#places-on-case-files) | `every_place_painting_is_wide_and_used_and_the_bureau_borrows_none` | 2026-12-26 |
| art.items | Every item has a painted icon, except the master seal, daylight lamp, stand-in projector and litany, which use vector stand-ins. The full-length preview has a painted figure for every armour with every main weapon. | Partly | [Equipment art and prompts](../../art/equipment/README.md) | `the_equipment_sheets_have_a_picture_in_every_cell`, `every_item_has_its_own_picture` | 2026-12-26 |

## Orchard Row and the Window · 26 December 2026

![Sera, the commuter and the Witness in a study of weight and silhouette](../../art/concepts/field-cast.svg)

The [cast review](art-direction.md#matched-cast-review) pairs Sera with a commuter and the three Window forms. The founders wear individual enamel patterns when their armour permits. Sera has a blue shoulder and forearm and checks over one shoulder. The commuter’s striped shawl stays in place through the turn. The Witness has a raised hood, the Aperture a diagonal lip and the Hollow a pale rim around a recessed eye. The shoulder recoils after the head snaps. The change still ends at 0.60 seconds.

Look first for the large shapes. The raised shoulders and shawl are easier to follow than the narrow enamel lines or the iris. In the first pass the arm straightened at the swap. The second pass keeps the hand by the strap and unfolds the elbow after the snap. The inspection camera can put a distant health bar across the subject. A player recognition trial and lower-end GPU measurements remain open.

On an M5 Pro with 48 GiB, the optimized development build with debug information rendered a 1280 × 720 logical window at 2560 × 1440 physical pixels. Four alternating pairs of launches gave 4 × (120 + 120) = 960 intervals per build. The median was 8.34 ms for both. The 95th percentile rose from 8.79 to 9.37 ms and the worst interval rose from 15.35 to 20.14 ms. Neither build exceeded 1000 ÷ 30 ms. Median peak process memory was 638.6 MiB before and 634.3 MiB after. These short runs cover the opening crowd and an orbit, independently of the recorded reveals.

The tests are `orchard_founders_wear_their_own_enamel_in_the_study_and_campaign`, `the_idle_gives_no_warning_of_a_window`, `shoulders_follow_the_snap_then_settle_before_play_resumes` and `a_window_changes_from_the_same_commuter_to_one_moving_eye`.

## Creatures and hired groups · 26 December 2026

The [street comparison](art-direction.md#creatures-and-hired-groups) covers 17 subjects. The Silt opens its throat, then flicks its tail. The Bulwark carries a broader fan. The Vatborn has an off-centre ridge and the free arm trails its breathing. The Stoker’s high fins follow its rib cage. The Borer rolls its low, scalloped muzzle. The living Husk searches with its head while the shell lists without breathing. Murmuration birds spread their forked tails and glide between wing beats.

The five crews keep their existing patches. Compare the high bowler and backward lean of the Tallymen with the low, quick head checks of Quiet Hours. The Sumpers stoop under their hoses. The Ferrymen shift sideways beneath wide hats. The Old Garrison stands tall beneath a low crest. The patrols still share a masked face. The Window’s hinged sleeve follows the satchel only for a commuter who carried one. The hold models the resting pose, so an interrupted civilian gesture can still change at the swap.

Across one instance of each of the nine GLBs, including all five birds, mesh primitives fell from 660 to 355. Triangles rose from 212,036 to 212,996. These counts include hidden parts and both forms of the Husk. They describe the files, not the number of draw calls in a mission.

On the 48 GiB M5 Pro, the optimized development build ran four alternating pairs per resolution. Each build contributed 4 × (120 deployment + 120 orbit) = 960 intervals per resolution. The mixed street differs from the Orchard Row scene above. Its median was 16.67 ms before and after at both resolutions.

| Physical pixels | p95 before → after | Worst before → after | Intervals over 1000 ÷ 30 ms before → after | Median peak RSS before → after |
| --- | --- | --- | --- | --- |
| 2560 × 1440 | 17.45 → 17.21 ms | 17.87 → 18.05 ms | 0 → 0 | 667.4 → 675.6 MiB |
| 1280 × 720 | 17.03 → 16.77 ms | 1022.10 → 17.65 ms | 1 → 0 | 672.5 → 677.3 MiB |

One baseline deployment at 720p stalled for just over a second. The cause is unknown. Keep that sample in the comparison. Display pacing can hide differences in render cost. A modest integrated GPU and a player recognition trial remain untested.

Checks include `rigid_creatures_batch_each_finish_once_per_joint`, `a_shell_cants_without_breathing_or_searching`, `patrols_have_distinct_builds_and_breathing_cycles` and `strap_hand_holds_then_unfolds_without_changing_arm_length`.

## Repeat the review

Run from the repository root. Use an empty output directory. The figure runs share the same camera and use accepted orders at a fixed 60 frames per second. Append `--frames` to a figure run for a sequence sampled every third frame. The entrance run writes three views per wing. The first view has normal fog.

```sh
mkdir -p /tmp/daymark-art
cargo run --example field_art -- /tmp/daymark-art
cargo run --example field_art -- /tmp/daymark-art rescue
cargo run --example field_art -- /tmp/daymark-art walk
cargo run --example field_art -- /tmp/daymark-art walk --reverse
cargo run --example field_art -- /tmp/daymark-art civilian
cargo run --example field_art -- /tmp/daymark-art reload --frames
cargo run --example field_art -- /tmp/daymark-art contact --frames
cargo run --example field_art -- /tmp/daymark-art reload --profile --frames
cargo run --example field_art -- /tmp/daymark-art equipment
cargo run --example field_art -- /tmp/daymark-art reload --detail --frames
cargo run --example field_art -- /tmp/daymark-art contact --detail --frames
cargo run --example field_art -- /tmp/daymark-art staff --frames
cargo run --example calyx_landmarks_check -- /tmp/daymark-art 1280 720 inlays
```

Compare the helmet and bag from both sides. Check that the medic steps forward for a standing patient, kneels for first aid, puts away the held prop, and comes back to rest. The rescue sequence shows stabilisation before pickup. The walk and civilian scenes spend the available points on a lift, a turn and step, and a set-down. Check that the hips stay over the shoulder as the carrier turns and that the head, elbows and knees hang clear of the pack. Add `--frames` and compare both angles. Look for the gloves closing on the waist and thighs before the body rises, a steady supporting arm during the turn, and release only after the patient is down. Before pickup and after set-down, check that the head rests low, the shoes are apart and the two knees bend by different amounts. The headless tests check these poses for the commuter, staff member and photographer, plus glove positions during a diagonal agent rescue.

The equipment run shows all six main silhouettes in the same order as the loadout list. Rebuild the shared shell with `scripts/build-models.sh --gear`. Check the enamel seam and glove contact at the side, then check the same outline at deployment. The detail camera hides the tactical overlay after deployment. During the swing, the hand tool and the main prop should never appear together. The head follows the shoulder turn and the lead knee flexes as the foot lands.

In the reload capture, look for the case leaving the belt, a blue cell in the left hand, then a return to rest. In the contact capture, follow the front foot through the step and the other figure’s shoulder as it comes to rest. Repeat with `--reverse` to check the gap between figures. These examples select a seed for a hit and send ordinary orders. The staff lineup groups all nine employers in a single scene for comparison. The clothes and animations use public information only.

The new paintings use free Antigravity. The text briefs and JSON generation records sit beside each source. Rebuild the Daybook with `python3 scripts/crop_catalogue.py` and the equipment sheets with `python3 scripts/cut_equipment.py` using Pillow and NumPy. The [model build](../../scripts/build-models.sh) bakes the Sculta kit. Run `scripts/check.sh` to check ledger references, asset inventories and runtime tests.
