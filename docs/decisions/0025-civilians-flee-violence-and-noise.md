# 0025: Civilians flee violence and noise (provisional)

- Status: proposed
- Built so far: see the rows for 0025 in [implemented.md](../design/implemented.md). Violence, noise, panic and exit selection are implemented.
- Date: 2026-12-15

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Today a civilian flees for two reasons only (ADR 0008, amended and reviewed): it is within `FLEE_RADIUS` (2) tiles of fire, electrified water or flood water on its level, or it witnesses a horror. A fight in plain view does nothing. A shopper two tiles from a melee kill keeps browsing, and ADR 0008's review says outright: "Gunfire alone does not make civilians flee for now". The pinning test is `gunfire_alone_does_not_make_civilians_flee`. ADR 0008 left "whether civilians also flee from enemies and gunfire" open, and proposed ADR 0023 (ranged combat, PR 20) repeats the current rule.

Clement asked on 2026-12-15 that civilians run when they see violence or hear gunshots and explosions. That needs rules for what counts as violence, how far noise carries, what quiet means (melee is quiet in ADR 0024, PR 21), where a frightened civilian runs, whether panic spreads, and what Windows do, since they hide among civilians (ADR 0021).

What exists on main: every attack is adjacent melee; breaking walls and props (`AttackPart`); gas lines that burn their cell and its neighbours when they burst; the civilian phase at the end of each round; `fog::sees` for civilian sight (range `fog::SIGHT_RADIUS` 8, own level). Guns, grenades and breaching charges are proposed in PRs 20 and 21, not built.

## Decision

Witnessing is unchanged: only horror events make witnesses (ADR 0008). Violence and noise make civilians **afraid**, which only changes how they move.

### 1. Two triggers: seeing violence and hearing noise

- **Seeing violence.** A civilian who can see (`fog::sees`) the attacker or the target of an act of violence becomes afraid. Violence is any attack by anyone, hit or miss (melee, a shot, a throw); a unit dying; a civilian being hurt; and a wall, prop or system being broken by an attack. Units walking about armed are not violence.
- **Hearing noise.** A civilian within an act's hearing radius of where it happened becomes afraid, whether or not it can see it. Walls do not muffle sound in the prototype. A difference in level counts as `LEVEL_NOISE` (4) tiles per level, so a gunshot on the street is heard on the deck above, a little less far.

Distance is counted the way the other civilian radii are: Manhattan steps in x and y (ADR 0014), plus the level penalty.

### 2. How loud each act is

| Loudness | Acts | Hearing radius |
| --- | --- | --- |
| Quiet | Melee attacks, unarmed strikes, a part damaged but not broken | 0 (seen only) |
| Crash | A wall, prop or floor broken; a water main or power conduit bursting | `CRASH_RADIUS` 6 |
| Gunfire | Any shot, hit or miss (when ADR 0023 lands) | `GUNFIRE_RADIUS` 8 |
| Explosion | A gas line bursting; grenades and breaching charges (when ADR 0024 lands) | `EXPLOSION_RADIUS` 12 |

On the 24 by 24 prototype map, gunfire on the utility spine is heard by most of the street, and the gas line in the market kitchen by nearly everyone on the ground. Quiet melee is the way to fight near a crowd without emptying the street, which matches ADR 0024's "melee is quiet" for scrutiny.

### 3. What being afraid does

- A staying bystander who becomes afraid starts fleeing (`Movement::Fleeing`) to an exit and keeps fleeing until it leaves, exactly as for hazards today. Evacuating civilians keep evacuating. The press never flee (ADR 0012); they still head for the chaos.
- **Timing.** Civilians notice violence and noise when the act happens, by the map as it is then (the same moment they already look for horrors, before and after every command). They move in the civilian phase, as now. A gunfight in a unit's turn empties the street at the end of the round, not mid-turn.
- **Fleeing away from danger.** A frightened civilian remembers the cell it fled from: the act it noticed, or the nearest hazard. It heads for the nearest reachable exit that is not closer to that cell than the civilian already is. If every exit is closer, it takes the nearest exit as today. Breadth-first, ties on the lowest cell, no randomness. This also changes fleeing from hazards, which today can run past the fire toward a nearer exit.
- **Keep the destination (2026-12-21).** Fleeing and evacuating civilians keep the selected exit while it remains reachable. Before every step, find a path using current terrain, hazards and occupants. If all paths to that exit are blocked, forget it and choose again using the same rules. Reopening an old exit does not undo a replacement. This prevents a change in distance from the danger reversing the destination on each step. Older recordings and already deployed missions without the layout flag `persistent_exits` retain the former stepwise choice. Store the rule and any remembered destination in the deterministic state hash for new deployments.
- **Panic spreads.** A staying bystander who sees another civilian start fleeing, within `PANIC_RADIUS` (3) tiles, becomes afraid of the same cell. It starts in the next civilian phase, so a scare spreads one ring per round. The press and evacuees never spread panic. Panic is never a witness.
- **Hide when cornered (2026-12-23).** Clement asked that civilians with no way out hide behind something. With no exit reachable, a frightened civilian walks to the nearest cell with cover from the cell it fears, using the same cover rule as a shot (ADR 0023). The place must be at least `HIDE_CLEARANCE` (3) steps from that cell and outside `FLEE_RADIUS` of any hazard. It stays there, visibly ducked, and checks for a way out before every step, so it runs as soon as an exit opens. Nobody hides from a fire or a flood. Older recordings and missions already in progress keep the former behaviour.
- With no exit and nowhere to hide, a frightened civilian steps away from the cell it fled from, or stays put.

### 4. Windows do not fear human violence

A Window that has not turned (ADR 0021) is unmoved by violence, noise and panic: it keeps its routine while the crowd runs. It still flees hazards, so it does not stand in fire, and it still witnesses and turns as before. The view still never shows its nature; only its behaviour gives it away.

This amends ADR 0021's "a Window witnesses, flees and evacuates like anyone else" for violence and noise only.

### 5. Unchanged

- Only horror makes witnesses. Gunfire still raises scrutiny once a round (ADR 0023, proposed), not witnesses.
- Scrutiny from fleeing civilians stays open (ADR 0008 review). Fear adds no scrutiny of its own.
- Civilian harm and its tally (ADR 0023, tactical.md) are not changed here; a hurt civilian is simply also violence that others can see.

## Reasons

- Civilians who keep shopping beside a fight read as broken, as civilians standing in a fire did before ADR 0008's amendment.
- Hearing by radius makes weapon choice political: a gunshot clears a street, which keeps civilians from seeing a horror later but sends them past whatever else is on the map; a knife keeps the street calm and full of eyes. A deliberate shot into a wall becomes a cheap way to clear a street, paid for in scrutiny (ADR 0023) and collateral.
- Seeing violence covers what hearing does not: a quiet melee kill in plain view still scares the people who saw it, but not the street behind a wall.
- Fleeing away from the danger stops a crowd sprinting through the firefight on its way to the nearest exit, and makes exits behind the fight the ones that empty first.
- Panic spreading one ring per round makes a scare visible as a wave, gives the squad a round to act before it reaches a group, and keeps the civilian phase deterministic.
- Windows that stand still while everyone runs give an attentive player a tell, and a dilemma: shooting the one who did not run is deliberate civilian harm to everyone watching (ADR 0023), and leaving it lets it witness and turn.

## Consequences

- Fights near crowds clear the map faster, so fewer civilians are present when a horror shows. Whether fear becomes the dominant way to avoid witnesses needs playtesting (ADR 0008 already asks this for hazards). If it does, the first levers are the radii and `PANIC_RADIUS`, then scrutiny for each civilian who flees.
- The prototype map changes: the squad fighting on the spine sends the market crowd west and south, away from it. Golden replays that include attacks or bursts will change their hashes; they need reviewing, not just re-pinning.
- The Window on the prototype map stays put when the shooting starts, so a playtest shows whether the tell is too easy to read. A shot to test the crowd costs a round of gunfire scrutiny.

## Implementation sketch

- `sim::civilians`: a `Fear` value (none, or afraid of a cell) and a `Noise` enum (`Quiet`, `Crash`, `Gunfire`, `Explosion`) with the radii above as named constants, plus `PANIC_RADIUS` and `LEVEL_NOISE`.
- `Battle::apply` collects the acts a command caused (where, how loud, attacker and target cells) and passes them to `Crowd::alarm(grid, &acts)` next to the existing `notice` call. The event list (`sim::events`) stays a read-out for the log and does not drive rules.
- The civilian phase: spread panic from civilians who started fleeing last phase, then move as today, with the exit filter in section 3.
- `Nature::Window` skips `alarm` and panic but not hazards.

## Tests

- A melee kill seen within sight range makes a civilian flee; the same kill behind a wall does not.
- A burst water main frightens a civilian 6 tiles away and not one 7 tiles away; a level above counts 4 more.
- A frightened civilian takes the exit away from the act when a nearer exit lies past it, and the nearest exit when every exit is closer to the act.
- Panic: a civilian 3 tiles from one who starts fleeing, in sight, flees the round after; one 4 tiles away does not.
- An unturned Window keeps its routine through violence and noise, flees a fire, and still turns after witnessing.
- The press never flee noise. Fear never makes a witness (property: witness count is unchanged by any number of quiet or loud acts with no enemy in view).
- `gunfire_alone_does_not_make_civilians_flee` is replaced by these tests.

## Review (2026-12-16)

Clement agreed with all three recommendations on 2026-12-16:

1. **Run away from the danger:** a frightened civilian takes the nearest exit that is not closer to the danger, as in section 3.
2. **Panic spreads** one ring per round, within `PANIC_RADIUS` (3) tiles, in sight.
3. **Unturned Windows ignore violence, noise and panic** (section 4), which amends ADR 0021 for those cases.

The rules are agreed; the record stays proposed until it is built and playtested.

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 6 (enemies hear the same noise) and 7 (civilians who flee off the map add scrutiny). Until it is accepted, the text above stands.

## Built (2026-12-17)

Built in `sim::civilians` (`Act`, `Noise`, `Crowd::alarm`, panic in the civilian phase) and `sim::battle`, with tests in `crates/sim/tests/fear.rs`. Where the text above left a choice, the code takes the reading below, picked as the most natural; each can be changed without touching the rest.

- **A part damaged but not broken frightens whoever sees it.** An attack that damages a part without breaking it is violence seen at the attacker and the target, and quiet, so it has no hearing radius (amended 2026-12-19: a stall hit in view startles the shoppers who see it).
- **A part broken by fire is heard but not seen as violence.** No one attacked it.
- **A dying unit** is violence seen at the cell where it stood, whatever killed it.
- **Witnesses run away from the horror they saw,** with the same exit rule as fear: the horror's cell is the cell they fled from. Before, they ran for the nearest exit, which could be past the horror.
- **"Not closer to that cell"** uses the hearing distance (x and y steps, plus `LEVEL_NOISE` per level), checked when choosing an exit from where the civilian stands (at every step in legacy missions). If no such exit is reachable, it takes the nearest exit; with none, it steps away from that cell.
- **When fear lands.** Acts in a unit's turn reach the crowd when the command ends. Acts in the environment phase (a fire bringing a stall down) reach it after civilians have moved, so those civilians start running in the next phase.
- **Panic spreads from the cell where the civilian started fleeing,** which is where it stands when the next civilian phase begins, before anyone moves. Staying bystanders within `PANIC_RADIUS` on that level who can see that cell become afraid of the same cell at the end of that phase, and run from the next one.

## The first mission (2026-12-24)

Clement asked that the rules agree with each other. Orchard Row, the map of The Morning Shift, still had the crowd rules from before 2026-12-21, so people there behaved differently from everyone the player meets later. It now uses the same rules: a frightened person keeps to one exit, hides when there is no way out, runs out through a hazard, and draws scrutiny by fleeing. Attempts and recordings from before the change keep the old ones.

Scripted runs of the four-agent search (400 per setting, with some turns skipped at random and a squad that shoots back) all win. With the waiting rule below in place, more bystanders get out than under the old rules and about as many or fewer runs lose an agent:

| Turns skipped | Bystanders out, old rules | New rules | Runs losing an agent, old rules | New rules |
| --- | --- | --- | --- | --- |
| 5% | 4.88 | 5.85 | 21 | 24 |
| 10% | 4.63 | 5.12 | 33 | 24 |
| 20% | 4.06 | 4.48 | 38 | 21 |

## Waiting for an exit (2026-12-24)

"Keep the destination" gave up an exit whenever its path was blocked, even by another person on the way out through it. Someone one step behind in a corridor turned round and committed to the far exit.

A fleeing or evacuating civilian now waits, or closes up, while the only thing in the way is people leaving by the same exit. Everyone in such a line is nearer to the exit than the person behind, so it always moves. These still make a person choose again:

- a unit, a hazard or a broken path;
- someone heading for a different exit, staying put, or unable to move;
- standing in a hazard, where nobody waits.

In 2,326 scripted missions played both ways, 7,118 civilians got out against 6,228 before. The squad won 1,961 against 1,967. Attempts and recordings without the layout flag `queues_at_exits` keep the old choice.

## Proposed amendment (2026-12-17): bulk, loudness and heavy weapons

ADR 0024's proposed amendment of 2026-12-17 (bulk, loudness and heavy weapons) amends this record too: a Muffled row (radius 3) for suppressed weapons, and heavy weapons' shots are Explosion loud (section 2). Until it is accepted, the text above stands.
