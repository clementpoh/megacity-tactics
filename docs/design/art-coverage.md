# Art and animation coverage

[Design guide](README.md) · [Art direction](art-direction.md) · [Rules ledger](implemented.md) · [Entrance review](playtests/entrances.md)

**Built** means the named work appears in play. **Partly** means a shared model, pose or illustration still has to do more than one job. **Not built** includes concept studies. The last column dates the review. The checks catch missing assets and behaviours. Review the captures for readability, contact and silhouette.

| ID | What the player sees and what remains | Status | Source or review | Automated checks | Checked |
| --- | --- | --- | --- | --- | --- |
| art.squad | Six numbered seats. Body proportions and movement follow the soldier on redeployment. Anonymous missions use seat profiles. Numbers are a close detail. Keep the HUD for identification. | Built | [Uniforms](../../crates/game/src/models/gear.rs) · [stance](../../crates/game/src/models/motion/stance.rs) | `every_seat_and_uniform_resolves_to_loaded_parts`, `standard_issue_and_individual_movement_survive_turns_and_restarts` | 2026-12-25 |
| art.outfit | Seven armour choices vary helmet, plates and soft kit. Medical case and jammer take priority over the ordinary bag. Armour still shares the base suit. Held equipment and belt contents lack a complete set of individual models. | Partly | [Medical case](../../art/sculta/gear/pack-clinic.sculta) · [jammer](../../art/sculta/gear/pack-relay.sculta) | `shipped_glbs_match_the_models_the_game_loads`, `model_geometry_and_texture_payloads_are_unique` | 2026-12-25 |
| art.motion | Idle, walk, turn, aim, attack, injury and recovery use the shared human rig. | Built | [Locomotion](../../crates/game/src/models/motion.rs) | `a_multi_cell_walk_animates_the_shipped_rig_and_returns_to_idle`, `a_hurt_agent_guards_their_side_until_restart_without_moving_the_marker` | 2026-12-25 |
| art.hands | Standing treatment, first aid, restraints, lifting, carrying, setting down, operating and throwing have timed gestures. Actions share reaches. Hands can stop short of adjacent targets and the timing of a surface effect can precede release. | Partly | [Accepted orders](../../crates/game/src/battle_view/feedback.rs) · [arm poses](../../crates/game/src/models/motion/hands.rs) | `only_accepted_orders_start_a_gesture`, `both_arms_keep_length_while_reaching_and_releasing` | 2026-12-25 |
| art.rescue | Downed agents and civilians fold over the left shoulder, with their head behind and boots in front. The carrier braces the legs with the left arm. A civilian’s cross and countdown travel beside the carrier’s arrow, with corner marks at floor level. The Ferrymen’s crate stays in both hands. Conscious escorts walk in front. Check the transitions with the rescue capture below. | Built | [Shoulder pose](../../crates/game/src/models/motion/passenger.rs) · [crate](../../crates/game/src/battle_view/goods.rs) | `the_same_patient_rises_onto_the_shoulder_and_returns_to_the_floor`, `civilian_stays_on_the_shoulder_through_a_turn_and_a_step`, `the_panel_and_the_log_follow_the_crate` | 2026-12-25 |
| art.people | Public, staff, press and patrols have shared figures. Distinct clothing, crests and behaviour carry much of the identity. The hired groups still need individual studies. | Partly | [People](../../crates/game/src/models/people.rs) · [groups](../../art/concepts/armed-groups/README.md) | `an_evacuating_civilian_recolors_its_existing_figure` | 2026-12-25 |
| art.creatures | Silt, Window, Vatborn, Bulwark, Stoker and Borer have models and movement. Both Stoker sizes share a rig. The Borer has no painting yet, and its Daybook picture is a render of its model. | Built | [Studies](../../art/concepts/creatures/README.md) | `silt_crawl_in_two_beats_lose_gloss_and_recover_in_water`, `a_window_changes_from_the_same_commuter_to_one_moving_eye`, `vatborn_drags_the_loaded_fist_then_strikes_and_recovers`, `creature_scenes_have_four_limbs_and_the_stoker_organ_tracks_discovery_and_shutdown`, `creature_pivot_lifts_feet_and_strike_recovers_to_rest` | 2026-12-25 |
| art.drafts | Afterimages and Murmurations have first paintings only. Later creatures await selection, models and motion. | Not built | [Act One studies and prompts](../../art/concepts/creatures/README.md#act-one-studies) · [later roster](../../art/catalogue/README.md#designed-not-in-the-game-yet) | — | 2026-12-25 |
| art.sites | Eight new inlays distinguish the lift approaches in both wings. The Reserve keeps its own banking, office and vault floors. | Partly | [Entrance audit](playtests/entrances.md) · [floor meshes](../../crates/game/src/city/fittings/tiles.rs) | `catalogue_has_unique_meshes_and_measured_wear_surfaces`, `every_section_preserves_its_story_workplaces_and_utilities` | 2026-12-25 |
| art.office | VIGIL has its nine-room cutaway. Additional animated occupants are deferred pending a separate visual review. | Partly | [Headquarters](../../art/concepts/README.md) | `the_centre_rooms_follow_the_live_campaign` | 2026-12-25 |
| art.daybook | Every current page has a picture. Fifteen new cuts replace eight stills and seven borrowed subjects. VIGIL retains its crest. | Built | [Paintings and prompts](../../art/catalogue/README.md#picked-paintings) | `every_page_has_its_own_square_picture_and_no_picture_is_left_over`, `every_stand_in_picture_is_listed_as_still_to_paint` | 2026-12-25 |
| art.items | Eleven icons have painted replacements. Nine items for friends use vector stand-ins. The full-length preview has a corrected first row. Three main items and the coat still share figures. | Partly | [Equipment art and prompts](../../art/equipment/README.md) | `the_equipment_sheets_have_a_picture_in_every_cell`, `every_item_has_its_own_picture` | 2026-12-25 |

## Repeat the review

Run from the repository root. Use an empty output directory. The figure runs share the same camera and use accepted orders at a fixed 60 frames per second. Append `--frames` to a figure run for a sequence sampled every third frame. The entrance run writes three views per wing. The first view has normal fog.

```sh
mkdir -p /tmp/daymark-art
cargo run --example field_art -- /tmp/daymark-art
cargo run --example field_art -- /tmp/daymark-art rescue
cargo run --example field_art -- /tmp/daymark-art walk
cargo run --example field_art -- /tmp/daymark-art walk --reverse
cargo run --example field_art -- /tmp/daymark-art civilian
cargo run --example calyx_landmarks_check -- /tmp/daymark-art 1280 720 inlays
```

Compare the helmet and bag from both sides. Check that the medic steps forward for a standing patient, kneels for first aid, puts away the held prop, and comes back to rest. The rescue sequence shows stabilisation before pickup. The walk and civilian scenes spend the available points on a lift, a turn and step, and a set-down. Check that the hips stay over the shoulder as the carrier turns and that the head, elbows and knees hang clear of the pack. Check that the lift approach is recognisable under the movement overlay before rotating.

The new paintings use free Antigravity. The text briefs and JSON generation records sit beside each source. Rebuild the Daybook with `python3 scripts/crop_catalogue.py` and the equipment sheets with `python3 scripts/cut_equipment.py` using Pillow and NumPy. The [model build](../../scripts/build-models.sh) bakes the Sculta kit. Run `scripts/check.sh` to check ledger references, asset inventories and runtime tests.
