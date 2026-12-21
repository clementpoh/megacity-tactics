# The Morning Shift

[Design guide](README.md) · [Civilian rescue](tactical.md#civilian-harm) · [Evacuation objective](tactical.md#section-objectives)

> **Bureau of Civic Assurance · Incident 001**
>
> Orchard Row, Garden District · Irrigation gallery
>
> Five members of a Caisson inspection crew failed to return from the morning shift. Building management reports no equipment faults. The access log records five departures at 06:42. None of the five reached home.
>
> **From the shift supervisor**
>
> They signed out my lift key. I collected it from the hook myself this morning. The key was still warm.

## Playable Orchard Row study

Run `cargo run -- --section orchard` to play this section outside the campaign.
The six agents start at the west tram stop. The two stairs and the inspection
lift connect the concourse to the irrigation gallery. A gap in the deck
beside the queue gives a view of the pool once the steam clears. Moving the
queue early can avert a sighting. The console beside the pool renews the
screen. Both stairs have dry routes to the service exit.

The [six paintings](../../art/concepts/morning-shift/README.md) guide the
architecture and clothing. The three amber lamps identify the lift on both
levels. Inspect the log, trolley, lift, radio and five pairs of shoes by
hovering or opening the tile menu. The study uses the shared character rigs,
with changes to clothing and accessories. The tram is scenery.

The ordinary evacuation objective is active from the first turn. Three safe
bystanders complete it, even if everyone stays upstairs. Stabilise a bleeding
bystander for 2 AP. Use the patient’s menu to pull them back or pick them up.
A carrier can hand a patient over on any of the three exits. If fewer than
three bystanders survive, the mission fails. The five missing
workers remain unaccounted for. The case file, dialogue, lift outage,
individual extraction and campaign handoff remain proposals.

For a repeatable visual check, run
`cargo run --example calyx_landmarks_check -- /tmp/orchard 1440 810 orchard`.
Frames 0000 and 0007 show normal play at deployment and after riding the lift.
Frames 0001–0006 reveal terrain for comparison with the paintings. They leave
hidden people and creatures under the ordinary visibility rules.
