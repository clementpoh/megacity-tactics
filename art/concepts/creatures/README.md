# Creature studies

Read each row from A to C. The selected designs are **Vatborn C**, **Bulwark B** and **Stoker B**. Keep the other studies as possible variants for later. The figures show weight and stance. Use the tactical grid for scale.

![Three options each for the Vatborn, Bulwark and Stoker](lineup-v1-local.jpg)

## Selected designs

**Vatborn C · Heavy forearm.** The single planted fist makes the gait recognisable even in a small greyscale image. Let that shoulder drop as the hand takes the weight. Keep the short arm clear of the chest so it remains visible. The pale growth across the wrist links the Vatborn to the Bulwark.

**Bulwark B · Crown of plates.** The high fan gives the creature a distinct front. Keep the forearms planted and the hind legs flexed. From the side, the last long plate should end above the middle of the body so the plum flank stays visible. The [gold study](bulwark-gold-v1-local.png) brings the original ivory closer to the [game's armour colour](../../../docs/decisions/0046-bulwark.md). Check that the crown does not hide a neighbouring agent from the game camera.

![Bulwark B in profile and two oblique views with gold front plates and a plum flank](bulwark-gold-v1-local.png)

**Stoker B · Vaulted ribs.** Daylight between the ribs makes the heat organ readable. Keep the gaps wide enough to see the glow when zoomed out. Both sizes use the same four-legged model. The [field study](../../../docs/design/enemies.md#stoker-field-study) uses three states. From left to right the organ is unknown, exposed and disabled. In game the disabled organ contracts and stops pulsing.

![Stoker B at the same angle with an orange, bright gold and cold blue-green organ](stoker-states-v1-agy.jpg)

## Tactical models

![Bulwark B and Stoker B in the painting, Sculta and the tactical camera](models-v1-local.jpg)

The middle column shows the [editable Sculta scenes](../../sculta/creatures). The right column shows the first in-game models at the starting camera angle. [Vatborn C](../../sculta/creatures/vatborn.sculta) has its own single-cell study. Its weight shifts over the ivory wrist while the smaller hand swings free. Run `cargo run -- --section vatborn` to inspect the stance, then pass both turns to see the approach and strike.

### Surface and movement pass

![The first in-game models beside their textured versions](finishes-v2-local.jpg)

The Bulwark plants its knuckles and lowers its shoulders as it shifts its weight. The Stoker takes two shorter strides per tile and flicks its head at rest. The screenshots show the disabled organ so the fractured ribs are visible without steam.

The current models share the Vatborn’s muscle profiles. Keep the Bulwark’s tapered gold plates distinct from the skin. The Stoker has a softer membrane and curved ribs with open gaps. The [Window](../../sculta/figures/window.sculta) uses a single globe shared across three head shapes. Only the selected shape appears after the neck snaps. Its public outfit comes from the initial crowd.

Run `scripts/build-models.sh --creatures` to export all eight families, including the empty shell. The [figure textures](../../../scripts/texture_figures.py) cover the Window and Silt. The [creature textures](../../../scripts/texture_creatures.py) cover the rest. The Python models combine rigid pieces by material within each moving joint. The five birds reuse the first bird’s meshes. Sculta faces −Y with feet at −0.40. On the Vatborn, Bulwark and Stoker each limb has three sibling groups. For example, `front_l`, `front_l_lower` and `front_l_foot` share bind coordinates. The [gait solver](../../../crates/game/src/battle_view/creatures/gait.rs) places the joints between the moving torso and the feet. The head and the Stoker’s `bellows` follow the torso. The `heat organ` material keeps its membrane pattern through each state change.

The [Borer](../../../docs/decisions/0059-borer.md) has no Sculta scene. Its [painting](borer-v1-agy.jpg) came after the model and follows a render of it. [scripts/model_borer.py](../../../scripts/model_borer.py) builds it with the same part names, and `cargo run -- --section borer` shows it. Its lapping crust is pressed full of masonry, two shovels do the digging, and a ring of alloy plates takes the place of a face.

The [Husk](../../../docs/decisions/0060-husk.md) is made the same way, by [scripts/model_husk.py](../../../scripts/model_husk.py), and its [painting](husk-v1-agy.jpg) also follows a render. The painting shows the shell. The script builds the living animal and its shell, which has the flank open and the ribs empty. Both share one set of joints, so the game can swap them when it gets up. `cargo run -- --section husk` shows both.

Use `cargo run -- --section bulwark`, `cargo run -- --section stoker-large` or `cargo run -- --section stoker` to inspect them. For repeatable captures run `cargo run -p megacity-tactics --example shot_check -- <output-dir> <section>` with the same section names. Append `walk` after `bulwark` or `stoker-large` to capture movement at 30 frames per second. The Stoker capture disables its organ before the breach.

### Combat animation

The [combat poses](../../../crates/game/src/battle_view/creatures/action.rs) use the same joints as the walk. During a turn the head leads and the feet lift in diagonal pairs. The Bulwark loads a shoulder before a ram, braces and flashes its plates on a block, and buckles at the front when defeated. A damaging hit rolls it sideways. The Stoker springs forward to strike, spreads its `cage` before releasing steam, and folds its feet inward on defeat. The organ cools and contracts when the disabling hit lands.

Append `actions` to the Bulwark capture for a block and a collapse, or to the large Stoker capture for a breach and steam release. Use `stoker-large defeat` to inspect the Stoker’s final hit and collapse. These sequences run the study commands at 30 frames per second.

## Sources

| Painting | Brief | Record |
| --- | --- | --- |
| [Vatborn](vatborn-v1-agy.jpg) | [Three builds](vatborn.txt) | [Generation](vatborn-v1-agy.json) |
| [Bulwark](bulwark-v1-agy.jpg) | [Three plate shapes](bulwark.txt) | [Generation](bulwark-v1-agy.json) |
| [Stoker](stoker-v1-agy.jpg) | [Three body plans](stoker.txt) | [Generation](stoker-v1-agy.json) |
| [Bulwark B](bulwark-angles-v1-agy.jpg) | [Plate coverage](bulwark-angles.txt) | [Generation](bulwark-angles-v1-agy.json) |
| [Stoker B](stoker-states-v1-agy.jpg) | [Heat and steam](stoker-states.txt) | [Generation](stoker-states-v1-agy.json) |
| [Borer](borer-v1-agy.jpg) | [Tunneller](borer.txt) | [Generation](borer-v1-agy.json) |
| [Husk](husk-v1-agy.jpg) | [The shell](husk.txt) | [Generation](husk-v1-agy.json) |
| [Gold plates](bulwark-gold-v1-local.png) | Local colour study | [Retouch](bulwark-gold-v1-local.json) |
| [Lineup](lineup-v1-local.jpg) | Local comparison sheet | [Layout](lineup-v1-local.json) |

## Act One studies

Both are visual proposals for the [draft roster](../../../docs/design/enemies.md#shape-of-the-roster). The Murmuration is [playable](../../../docs/design/enemies.md) since. The Afterimage has no unit, model or animation.

**[Afterimage](../afterimages-v1-agy.jpg)** · [brief](../afterimages.txt). A dark commuter remains at the tram stop. The raised hand and the paving crossing the coat work at portrait size. The copper offset is hard to see and the bystander looking away could be anyone. Try one displaced shoulder and heel against a bright floor, then compare with a civilian and a Window from above.

**[Murmuration](../murmurations-v1-agy.jpg)** · [brief](../murmurations.txt). The garden bird's crest and sea-green wings survive the change. From above the broken ribbon over the terraces reads more clearly than a single bird. Check a small flock over a busy walkway before choosing its scale. Keep the ground and neighbouring units visible between wing beats. The [playable flock](../../../docs/decisions/0061-murmuration.md) has five birds, built by [scripts/model_murmuration.py](../../../scripts/model_murmuration.py). `cargo run -- --section murmuration` shows it.

### Distance review

Compare each subject as a crop at 82, 44 and 24 pixels high. These are painting studies. Gameplay camera tests still need approval of a silhouette.

- At 44 pixels the Afterimage’s raised hand still reads. At 24 pixels the offset vanishes and it resembles an ordinary passenger in shadow. Try displacing the shoulder and heel before modelling.
- The full Murmuration has a strong sweep at illustration size. Against the terraces at 24 pixels the individual wings disappear. A single bird retains its forked outline. Try a prominent lead bird with an intermittent trail and compare it with the original flock over a busy street.

The Afterimage silhouette is not approved for a model yet.
