# Caisson · The night shift

*Foundation Cut · Maintenance tunnels · Lift junction · B26–B23*

> The night shift clocked out twice.
>
> Both cards are warm. The second shift ends tomorrow.

The [incident and time clock](../../../crates/game/src/city/fittings/traces.rs) give us the story. The [assembly halls](../hq-margins-v2-agy.jpg) give us the scale of the founding city. These studies follow a smaller crew deeper underground.

## 1 · The descent

![A lift opens onto an iron bridge beside a green meter booth, high above the lower galleries.](descent-v1-agy.jpg)

[Brief](descent.txt) · [Generation record](descent-v1-agy.json)

The worker leaning on the rail makes the height of the vault legible. Keep the broad stretches of bare concrete between the lamps. The shaft needs enough empty space to see the footbridges fall away into shadow.

The booth is the landmark. Its ochre barrel roof, dark green mullions and three round lamps under the window carry across the other two studies. Keep the lamps low so the booth is still recognisable when the roof cuts away.

## 2 · The interrupted shift

![Two punched cards with the same clipped corner and red stamp lie between a green time clock and a steaming mug. The booth is visible through the window.](interrupted-shift-v1-agy.jpg)

[Brief](interrupted-shift.txt) · [Generation record](interrupted-shift-v1-agy.json)

The jacket is still on the chair and the tea is hot. The worker at the rail has gone. The two cards repeat the same pattern of punched holes under the same ochre stripe. The player can see the duplication before reading the time clock.

Keep this detail at the entrance desk on B26. Leave enough dark timber between the two cards to separate them from above. The inspection text supplies the date.

## 3 · The rescue

![Two rescuers face the worker on the booth landing. A narrow gantry runs past the pump to a second stair on the right.](tactical-cutaway-v1-agy.jpg)

[Brief](tactical-cutaway.txt) · [Generation record](tactical-cutaway-v1-agy.json)

The worker is visible from the foot of the direct stair. The long way around crosses the right-hand gantry above the pump. At thumbnail size the booth roof and the two sloping flights still stand out, even in greyscale. Check the worker’s silhouette again with fog and the objective marker on.

### Where the painting departs from the map

Use the [front section](../../../crates/sim/src/venues.rs) and its [upper galleries](../../../crates/sim/src/venues/galleries.rs) for the playable geometry. The study concentrates on the two lower levels. The full junction has four.

- **B26** holds the entrance and time clock. The painting adds a short stair going down beside the foot of the main stair. Omit that extra descent. Keep the large open shaft in the first painting beyond the walkable floor.
- **B25** holds the worker in the meter booth. Keep the door clear where the stair meets the gantry. The lift serves B26 and B25.
- **B24 and B23** have staggered return walks. The painting compresses them into the background. Check both from the tactical camera with the near side cut away.

Play the current rescue with `cargo run -- --section caisson`.
