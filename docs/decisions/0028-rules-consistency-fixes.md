# 0028: Rules consistency fixes (provisional)

- Status: partially adopted, remaining sections proposed. See [Implementation status](#implementation-status) for the current rules.
- Date: 2026-12-17

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

A consistency audit on 2026-12-17 read every ADR, the design docs, ADR 0024 (equipment) and ADR 0027 (downed units), then still unmerged, and the sim code. It found rules that disagree, and rules that combine badly. The one code bug it found (cover dropped between levels) is fixed separately, in PR 26.

Clement set the guiding principle for resolving them on 2026-12-17: **things should be intuitive and natural.** Each fix below picks the rule a player would expect without reading it, and keeps the number of special cases low. Each one names the records it amends. None changes a number someone already chose.

## Implementation status

[ADR 0035](0035-mission-consequences.md) adopts section 1 and the accidental injury row of section 3. The prototype now uses 80% frontal melee and 100% flanks. ADR 0036 also adopts the deliberate harm rate for a shove that injures its civilian target. The civilian rules below adopt section 2, the costs in section 3, the civilian effects of fire and electricity in sections 5 and 8, and the wake rule in section 9. Restraint is built under [ADR 0027](0027-unconscious-bleeding-out-and-captives.md), and armour soaks hits under [ADR 0024](0024-equipment-and-loadouts.md). Sections 6 and 7 (noise and fleeing), 10 (end of a round) and 11 (reach) are built. A flank that ignores armour (section 4) and shooting civilians on purpose remain proposals. Confirmed in-sight area harm now counts as deliberate; hidden civilians, chain reactions, cook-offs and earlier attempts stay accidental.

### One rule for fire, reach and the end of a round, 2026-12-24

Clement asked that the rules be coherent and not contradictory. The check found the same fire treating two people differently, and one action with a shorter reach than the rest. Claude picked these two fixes from the proposals below, and they were merged with the pull request.

- **A burning agent can be saved (section 5).** A burn takes one extra turn off a bleeding agent, or restarts the bleeding of a stable one. First aid puts the fire out. An agent still lying in a fire catches light again. This is the rule civilians already had. Before, an agent who went down burning died at their next turn, even after first aid. A direct hit on someone who is down is still fatal. So is fire to an enemy who has been knocked out. A field stim wakes an agent but does not put them out.
- **Evacuation orders reach all eight neighbours (section 11),** refused only past a corner sealed by two walls. Faction officers who help civilians use the same reach.
- **The end of a round (section 10)** is pinned by a test: casualties bleed or wake, Windows turn, people take fright and move, crews act, then surfaces tick.

Each recorded dispatch stores `even_rescue`. When it is missing, a save or recording keeps the earlier fire and reach rules.

### Fleeing and hazards, 2026-12-23

Sections 7 and 8 are built. Bystanders who flee off the map count, in pairs, as they leave. People the squad evacuated and patients carried out do not. Someone standing in a hazard with no clear route takes the shortest way out through it, then flees as usual. They run through fire or live water only when they are already in one and there is no other way out. Someone in plain water wades the long way round, or stays there if fire closes every side. The press step out of a hazard the same way and go back to filming. Live water still holds a person for the phase. Earlier recordings and missions in progress keep the old rules.

### Civilian casualties, 2026-12-21

Civilians have 3 HP. Ordinary impact damage applies once, including strays, each blast, falls, slams and dropped loads. A forced landing on fire or live water inflicts at least 1 damage. A down person occupies their tile, cannot be pushed and takes no actions. [Civilian transport](0027-unconscious-bleeding-out-and-captives.md#civilian-transport-2026-12-21) lets an agent pull or carry them and delays waking until set down. Another damaging impact kills them. Previous witness testimony remains on record.

At each round boundary resolve civilian health before turning Windows, panic, movement and the environment. Bleeding lasts 3 civilian phases. Fire refreshes burning for 3 phases and deals 2 damage per phase. While down, a burn costs an extra bleed tick or restarts bleeding from unconsciousness. Standing in live water prevents movement for the phase. Stabilising within melee reach costs 2 AP, extinguishes burning and starts 3 phases of unconsciousness. A patient wakes at 1 HP and can act that phase. A previously alerted Window can turn then. A bystander retains an evacuation order or flees. Press resume filming.

Apply only the worst harm row per person. Double both financial and scrutiny amounts for press. Charge 1 host standing per death, a tunable value. Death removes the occupant from play and never adds an evacuation. A dead rescue subject or insufficient survivors for three evacuations ends the ordinary contract in defeat. East Ward still permits individual withdrawal and filing under ADR 0043.

Campaign journal 14 and tactical recording 16 store the health rule per dispatch. A missing field restores the old injury flag, old movement and original hashes, including on restart. Fresh deployments use HP. This amends the earlier injury and surface rules in ADRs 0008, 0010, 0023, 0026, 0027 and 0035.

## Decision (proposed)

### 1. Only horrors make witnesses, and being a horror belongs to the kind

Before ADR 0035 every enemy unit in view made a witness (ADR 0008; `Battle::notice_horrors`). That was right while every enemy was a placeholder monster. Human enemies are now in the rules: faction gear (ADR 0022), pistols (ADR 0023) and capture (ADR 0027). A shopper who sees a security guard with a gun has not seen a horror.

- Each unit kind says whether it is a horror. Silt and turned Windows are; human enemies are not. Later roster kinds say so in their data.
- Seeing a human enemy makes no witness. Their violence still frightens civilians (ADR 0025) and their gunfire still raises scrutiny (ADR 0023), like anyone's.
- Amends ADR 0008 ("the only horror event in the prototype is an enemy unit in view").
- **The pump-station enemies are people** (Clement, 2026-12-17). Seeing them makes no witness, so on the prototype map only the Silt and the turned Window make witnesses. They keep their pistols and can be taken captive under ADR 0027.

### 2. A civilian who is hit goes down, like anyone

ADR 0023 and ADR 0026 say a civilian hit by a stray or caught in a blast "is wounded, flees". ADR 0027 gives civilians 3 HP, and every stray or blast deals at least 3. Under 0027 such a civilian is bleeding out, not running.

- A civilian takes damage like a unit. At 0 HP they are down under ADR 0027, so a shot civilian collapses and needs first aid. Above 0 they flee, as anyone hurt would.
- Replaces "wounded and flees" in ADR 0023 (consequences) and ADR 0026 (civilians in the blast area).

### 3. What harming a civilian costs

ADR 0023, 0026 and 0027 call acts "deliberate harm" or "accidental harm", and nothing scores either. tactical.md also says "bystanders witness a killing", which contradicts horror-only witnesses.

- **Harm is a story, not a sighting.** It never makes a witness. Each harmed civilian adds to the mission's scrutiny and appears on the results screen as its own cover-up line, beside the witnesses:

| Harm | Scrutiny | Cover-up cost |
| --- | --- | --- |
| Accidental injury (down or hurt) | +1 | 10 |
| Deliberate harm (attack or knock-out) | +2 | 20 |
| Death | +3 | 40 |

- The cover-up cost is multiplied by the scrutiny band, as witness costs are (ADR 0012). A press member's harm counts double, as press witnesses do.
- **Standing:** each death costs standing with the district's owner, on top of the collateral formula (ADR 0008). Senate standing waits until the senate is a faction in the city layer.
- **What counts as deliberate.** Targeting a civilian directly is deliberate, as before. So is area damage, once the preview has listed civilians in the area and the player confirmed. Area damage that reaches a civilian the preview could not show (a stray, a chain reaction, a cook-off) stays accidental. This closes the gap where a grenade at a suspect's feet counted as an accident while a shot counted as deliberate.
- An unturned Window counts as a civilian here, as ADR 0023 already says.
- tactical.md, "Civilian harm" point 1, now reads that a death is a bigger story (scrutiny and cover-up cost), not that bystanders witness it.

### 4. A flank gets past armour

The original melee base of 100 left the flank bonus ineffective. ADR 0035 reduces the base to 80. enemies.md says the Bulwark is "armoured in front, flank it", but armour (ADR 0024) has no direction.

- A melee attack from outside the target's front arc ignores the target's armour points: the blow comes where the target cannot brace. The +20 to hit stays in the formula, so Clement's ruling is kept, not removed.
- A kind with front plating (the Bulwark) can only be hurt in melee from outside its front arc, or by its stated weaknesses. That is a kind rule, written when the Bulwark is built.
- Amends ADR 0019 ("Flanking") and ADR 0024 (armour). Shot accuracy ignores target facing (ADR 0023). [ADR 0046](0046-bulwark.md) gives only the Bulwark directional protection against ranged damage.

### 5. Down bodies in fire and blasts

ADR 0027 says any lethal damage kills a down unit, and fire, burning and blasts are lethal. With fire spreading a cell a round and no carrying, a soldier who drops beside a fire dies before anyone can reach them.

- **Statuses keep ticking while a unit is down.** A burning body keeps burning.
- **An attack on a down unit kills it:** melee, a shot, a stray or a blast. Finishing someone off is deliberate.
- **Fire and burning hurt a down unit without killing it outright.** Each tick makes an unconscious unit bleed out, or takes one turn off a bleeding-out unit's count. A rescue stays possible for at least a turn.
- **Stabilise also puts out Burning.**
- Amends ADR 0027.

### 6. Enemies hear noise

Implemented for campaign dispatches under [ADR 0038](0038-campaign-pressure.md).

- An enemy that hears an act within its hearing radius (the same table and level penalty as ADR 0025) turns to face where it happened at the start of its next turn, at no cost. It learns no unit's position; if it then sees someone, the usual approach rule takes over.
- Melee stays quiet, so it is the way to take a guard without alerting the next one.
- Creatures use the same rule unless their kind says otherwise.
- Each listener hears independently. Nearby standard enemies can also relay sightings under ADR 0038.

### 7. A crowd running away is news

Gunfire adds +1 scrutiny once a round however many shots, and it frightens every civilian within 8 tiles (ADR 0023, 0025). One cheap shot a round can empty the map of potential witnesses.

- Every `FLED_PER_SCRUTINY` (2) civilians who flee and leave the map add +1 scrutiny, counted as they leave. Evacuated civilians add nothing: an orderly evacuation is not a panic.
- Adopts the link ADR 0008 and ADR 0025 left open. Clearing a street stays possible, at a price the scrutiny bar shows.

### 8. Caught inside a hazard, people run out through it

A fleeing civilian never enters a hazard cell (ADR 0008, amended), so one standing inside a gas blast's fire has no route and stays put.

- A civilian standing in a hazard leaves by the shortest way out, even through hazard cells, then flees as usual.
- Fire burns civilians as it burns units (Burning, ADR 0009), once civilians have HP (ADR 0027). Electrified water knocks them down. Until then, surfaces still do not affect civilians.
- Amends ADR 0008 and ADR 0010 ("surfaces do not affect civilians yet").

### 9. Windows that are knocked out

ADR 0021 turns a Window at the end of a round once it has witnessed a horror. ADR 0027 stops an unconscious civilian from witnessing, but says nothing about one that witnessed before it went down.

- An unconscious Window does not turn. It turns at the end of the round in which it wakes, if it has witnessed a horror. A body does not change while it lies still.
- A restrained civilian never wakes in the mission (ADR 0027), so a restrained unturned Window never turns there. As ADR 0027 already rules, it is still a civilian to the agency: it adds no harm beyond the knockout, it is never a captive, and it goes back to the city still hidden.
- Amends ADR 0021.

### 10. One order for the end of a round

Several records each add a step to the civilian and environment phase. The order, as the code already runs the built steps (`Battle::start_new_round`):

1. Windows that witnessed a horror turn (ADR 0021).
2. Panic spreads from civilians who started fleeing last phase (ADR 0025).
3. Civilians move: fleeing, evacuating, routine, press (ADR 0008, 0012, 0014).
4. Surfaces tick: fire spreads and damages parts, gas tanks cook off, blasts and chains resolve (ADR 0010, 0026).
5. A new round starts. Fear caused in step 4 moves civilians in the next round's phase.

Down units' wake and bleed-out counts run on their own skipped turns, not in this phase (ADR 0027). The order is written into tactical.md.

### 11. "Next to" means the eight neighbours, everywhere

Attacks reach diagonal neighbours under the corner rule (ADR 0011, review); evacuation stayed orthogonal because the review ruled on attacks only. Stabilise, Restrain, Pick up and Place charge say "next to" without saying which.

- Every action on a neighbouring cell or unit uses the eight neighbours, refused when both cells beside a diagonal are walls. That includes evacuation, which needs a code change.
- Amends ADR 0008 (evacuation) and ADR 0011.

### 12. Smaller gaps in the equipment rules (ADR 0024)

- **A throw needs the thrower to see the cell,** as a shot does (ADR 0023).
- **A placed charge has a fuse of one round:** it goes off at its placer's place in the initiative order in the next round, even if the placer is down or dead.
- **Armour soaks attacks and blasts,** not burning or electricity. A vest stops shrapnel, not fire.
- **Withdrawal** was left open here. [ADR 0039](0039-founding-squad-and-recovery.md) later defined individual extraction and field recovery.

## Options considered

The main alternatives, by section:

- **1.** Keep "every enemy is a horror". Simplest, but wrong as soon as a human enemy appears.
- **3.** Make harm lower secrecy directly. That conflicts with ADR 0012's rule that only witnesses touch secrecy, and secrecy is not built.
- **4.** Drop the flank bonus entirely, or lower melee below 100. The first discards a ruling Clement made. The second breaks "melee stays sure" (ADR 0023).
- **5.** Keep "any lethal damage kills" with no exception. Consistent, but fire makes it feel arbitrary.
- **6.** Have hearing reveal positions to enemies. Stronger, but it turns every shot into a free scout for the AI and conflicts with ADR 0013.
- **7.** Count scrutiny per shot. That punishes a long firefight more than a loud one, and it does not price clearing a street.

## Consequences

- **Code to build:** a horror flag per kind (section 1), the harm tally and its report line (3), armour bypass on flank (4, with ADR 0024), down-unit damage (5, with ADR 0027), fleeing scrutiny (7), hazard escape (8), diagonal evacuation (11). Each lands with scenario tests in the same change, per AGENTS.md.
- **Golden values:** section 1 changes witness counts wherever a human enemy is in view. Section 11 changes evacuation reach. Review any snapshot that moves.
- **Records to update when each is built:** ADR 0008, 0010, 0011, 0013, 0019, 0021, 0023, 0024, 0025, 0026 and 0027 carry a pointer here.
