# East apartments · Breakfast for two

*Charter Row · Residential tower 1-13 · F42–44*

> The breakfast service keeps sending trays to a vacant flat.
>
> Two cups, one key. The tea is still hot.

These three paintings guided the [residential tower study](../../../docs/design/fittings.md#east-apartments-visual-study). Play the infiltration with `cargo run -- --section residence`.

## 1 · The landing

![A neighbour carries a basket along a sunlit gallery. Beside a closed blue door, two cups wait above a stack of green trays.](landing-v1-agy.jpg)

[Brief](landing.txt) · [Generation record](landing-v1-agy.json)

Opposite the lift, someone has hung a yellow shirt out to dry. There are shoes by the door and nasturtiums on the rail. On this side of the court, the only trace of a tenant is the pale patch where a nameplate used to be.

Keep the round lamp above the door. The brief called for a porthole. Moving the circle up into the scalloped tiles leaves the door solid and gives the apartments a shape that repeats across the court. The stack of teal trays belongs only at the vacant flat.

## 2 · The delivery

![Steam rises from two cups. A single brass key lies against the teal enamel beside a chip in the rim.](breakfast-v1-agy.jpg)

[Brief](breakfast.txt) · [Generation record](breakfast-v1-agy.json)

The key is small enough to miss on the walk from the lift. Close up, it sits in a clear patch of teal between the cups and the lip of the tray. Their handles point outwards, ready for two people.

The close-up brings the opposite balcony nearer and leaves the saucers off. In the game the tray stays at the entrance desk by the lift. The saucers leave a clear strip for the key. The steam curls above both cups.

## 3 · The way out

![Two inspectors stand near the lift. A teal strip leads to the terminal and branches west between the kitchen and sitting room.](tactical-cutaway-v1-agy.jpg)

[Brief](tactical-cutaway.txt) · [Generation record](tactical-cutaway-v1-agy.json)

The kitchen, laundry, sitting room and bedroom make the four corners easy to tell apart. Follow the strip from the lift to the terminal, then double back to the turn between the kitchen and the green sofa. Even at thumbnail size the dark floor inlay stands out against the oak. The terminal screen loses some contrast in greyscale. Keep the objective marker visible over it.

### Where the painting departs from play

- **F42.** The painting turns four flats into four rooms. Keep the [generated flats](../../../crates/sim/src/assembly.rs), their doors to the central hall and their outer service aisles. The [infiltration](../../../crates/sim/src/objectives.rs) uses the nearest suitable cell to the terminal anchor. The agent who reaches it must leave by the west exit. The inlay is a permanent architectural detail and cannot indicate a guaranteed path.
- **F43 and F44.** The painting moves the stair outside and largely omits the upper floors. Follow the [first gallery](../../../crates/sim/src/venues.rs) and [inward return](../../../crates/sim/src/venues/galleries.rs) for the actual stairs, landings and openings. The landing painting supplies the brass rails, laundry and planted edges.
- **The entrance.** Two figures establish scale in the painting. Check the full squad with fog and the HUD on. The tray stays on its existing cell by the lift. Keep the new door treatment away from walkable openings.

For the [location review](../../../docs/design/art-direction.md#reviewing-a-location), compare frames 0000 (deployment), 0001 (all floors) and 0002 (entry floor, rotated) in a fresh output directory. The last two reveal the terrain.

```sh
cargo run --example calyx_landmarks_check -- /tmp/east-apartments 1440 810 residence-live
```
