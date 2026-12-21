# The Morning Shift

*Orchard Row, Garden District · Incident 001 · Six approved reference studies*

Five members of an inspection crew signed out at 06:42. None of them reached home.

![A tram, an orange-tree trolley and a queue at the inspection lift](orchard-row-v1-agy.jpg)

The three amber lamps mark the lift on both levels. Follow the oranges from the porter's trolley to the fruit stall, then look for one floating in the pump room. The market above is still open.

## Scene studies

| Painting | Brief | Generation record | What to carry into the blockout |
| --- | --- | --- | --- |
| [01 · Orchard Row](orchard-row-v1-agy.jpg) | [Prompt](orchard-row.txt) | [Inputs](orchard-row-v1-agy.json) | Frame the west platform with a tram cropped at the edge. The arcade continues past the playable section. Keep the trolley out of the main path. |
| [02 · Five pairs of shoes](irrigation-gallery-v1-agy.jpg) | [Prompt](irrigation-gallery.txt) | [Inputs](irrigation-gallery-v1-agy.json) | Place five pairs on dry paving. Leave space for the duty radio, the key hook and a walk around the water. Light coming through the grille connects the two spaces. |
| [03 · A missed step](lift-queue-v1-agy.jpg) | [Prompt](lift-queue.txt) | [Inputs](lift-queue-v1-agy.json) | The queue takes a step and one commuter stays behind. The painting turns his whole body towards the viewer. Try a quieter version with his feet still towards the lift. |
| [04 · Two ways back](tactical-cutaway-v1-agy.jpg) | [Prompt](tactical-cutaway.txt) | [Inputs](tactical-cutaway-v1-agy.json) | Keep both outer stair flights readable when the lift stops. Check both landings from the tactical camera. |

![Dry shoes at the edge of the pump room](irrigation-gallery-v1-agy.jpg)

![A commuter stands still as the queue moves](lift-queue-v1-agy.jpg)

Use the hesitation only when a [Window turns](../../../docs/decisions/0021-windows-turning-and-shared-sight.md). Before that, the same clothes, face and movements can belong to any resident. The encounter can pass without a turn.

![Two-storey tactical study with three Bureau agents on each level](tactical-cutaway-v1-agy.jpg)

**Geometry to resolve in 3D.** The painting adds two short runs of steps behind the lower arches. Close these off in the prototype. Only the two outer stairs and the central lift connect the floors. Align the lift doors vertically, open the sightline through the grille and give the east steam control and service exit distinct silhouettes. Restore the shoes from study 02. The cutaway gives a composition to test against the [measured fittings](../../../docs/design/fittings.md). It does not establish tile counts or headroom.

## Costume studies

### 05 · The morning crowd

[Full sheet](residents-v1-agy.jpg) · [Prompt](residents.txt) · [Inputs](residents-v1-agy.json)

![Six residents in everyday clothes](residents-v1-agy.jpg)

From left to right, the porter, fruit seller, commuter, passenger, tram conductor and lunch carrier. Build the trolley, basket, satchel, folded parasol, ticket box and lunch tins as separate props. The porter changes age between the scene and the lineup. Use the older version for a character model and the forward lean from the platform for the pushing pose. Keep knees and elbows relaxed when the queue stops.

### 06 · Nine institutions

[Full sheet](faction-staff-v1-agy.jpg) · [Prompt](faction-staff.txt) · [Inputs](faction-staff-v1-agy.json)

![Working representatives of all nine factions](faction-staff-v1-agy.jpg)

| From left | Role | Shape to retain |
| --- | --- | --- |
| 1 · Senate of Daymark | Clerk | Long ivory drape and green folio |
| 2 · Pax Mutual | Concierge | Tapered navy jacket and diagonal bronze stripe |
| 3 · Wellspring Authority | Engineer | Short amber mantle and round meter |
| 4 · Watershed Conservancy | Inspector | Long pale coat and dark shoulder yoke |
| 5 · Caisson Syndicate | Shift supervisor | Ochre bib, hard hat and brass lift key |
| 6 · House Amarant | Orderly | Plum tabard over ivory sleeves and a white case |
| 7 · Panorama | Reporter | Cyan shoulder cape and studio headphones |
| 8 · Skyward | Steward | Pale hood and long loose scarf |
| 9 · Founders’ Reserve | Custodian | High collar, black coat and bond box |

**Small-scale check.** At roughly 64 and 36 pixels of standing height, the trolley, full skirt and cape remain distinctive. Greyscale makes the two dark formal suits harder to separate. For the Reserve, try a longer square coat and carry the bond box clear of the hip. For Pax, keep the silhouette narrow. Several sleeves touch in the lineup. Test the figures separately and from above before locking the meshes. These checks used reduced front views. The game camera and overlays still need a test with models.

## Sources

The [selected references](../README.md#images) supply the city, materials, anatomy and squad shapes. Each adjacent JSON file records the inputs, prompt and original image digest from the free Antigravity workflow. The six paintings informed the [playable study](../../../docs/design/opening-chapter.md). The artwork leaves lettering and interface elements to the game.
