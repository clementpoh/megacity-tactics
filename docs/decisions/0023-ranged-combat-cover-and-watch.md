# 0023: Ranged combat, cover and watch (provisional)

- Status: proposed for remaining features, implemented through section 6 and for prototype weapons. Drilled patrols go on Guard ([ADR 0022](0022-enemy-gear-and-procurement.md), 2026-12-24). Deliberate civilian targeting remains proposed.
- Date: 2026-12-15

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

The original prototype used melee alone. It cost 2 AP, dealt 4 damage and always landed. ADR 0035 later introduced 80% frontal accuracy. The design already assumes guns: "shooting, throwing and interacting with objects have varied costs" (tactical.md, Actions), "any map part can be targeted directly, so the squad can shoot a water main", rubble is "low cover" (ADR 0004), and ADR 0012 lists "gunfire in public" as a source of scrutiny. ADR 0022 says people escalate by gear and that each gear step adds a verb, so the first verb, shooting, needs rules before any gear can be built. The UX draft (PR 19) lists hit chance, cover, ranged attacks and overwatch as "waiting on rules".

What the rules have to fit:

- **Sight.** Line of sight (ADR 0007), a shared radius of 8 (ADR 0013), front arcs of five directions (ADR 0019), steam blocking sight (ADR 0010).
- **The map.** One part per cell: a wall or prop fills its cell, rubble is standable. Parts have HP, a material, an owner and sometimes an embedded system.
- **Politics.** A shot that misses in a city lands somewhere, and that somewhere belongs to someone. This is the game's distinctive part, so it should be on the screen, not abstracted away.
- **Readable previews.** The UX draft's rule: every preview comes from the same sim call the command uses, so the preview can't disagree with the result.
- **Clement's rulings so far.** The flank bonus is for melee only, not ranged (ADR 0019). No floating damage numbers; exact numbers live in the combat log (PR 19). Soldier aim adds to base accuracy.

## Decision

### 1. A shot is one percent roll, shown exactly

`Command::Shoot { unit, target }` makes one roll on the seeded RNG against the shot's hit chance, out of 100. The number the preview shows is the number the roll uses: no hidden bonuses, no streak protection, no "fudging" on any difficulty, because a mission must replay exactly from its seed and log.

```text
hit chance = weapon accuracy + shot mode adjustment (ADR 0040)
           - RANGE_PENALTY per cell beyond the weapon's optimal range
           - the target's cover against this shooter (0, 20 or 40)
           - REACTION_PENALTY if this is a watch shot (15)
           + HEIGHT_BONUS if the shooter stands on a higher level than the target (10)
           + the unit's aim and matching mode proficiency (ADR 0037)
clamped to MIN_HIT..=MAX_HIT (5..=95)
```

Range is counted the same way as sight: the greater of the x and y distance. **Height:** a shooter on a higher level than its target gets `HEIGHT_BONUS` (10), whatever the difference in levels; a shooter below its target gets no penalty. Cover still counts as usual: height does not cancel half cover.

**Shots at units.** A shot's chance is clamped to `MIN_HIT`..=`MAX_HIT` (5 to 95), so heavy cover never makes a shot pointless and point-blank can still miss. Melee follows ADR 0035. Damage is fixed per weapon; the only randomness is whether the shot hits and where a miss goes.

**Who can shoot what.** The shooter must see the target itself: its own line of sight, its own front arc and the sight radius (ADR 0013, 0019). Squad-wide sight is not enough ("squad sight" could be a later perk). A weapon's maximum range is at most `SIGHT_RADIUS`. Steam blocks a shot as it blocks sight, except between adjacent cells. Shooting faces the shooter toward the target at no extra cost, like any attack (ADR 0019), but a target behind the shooter is not visible, so the shooter must turn first (half an AP).

**Melee.** Adjacent units can choose a shot or a 4-damage melee attack with an 80% base and 100% flank chance (ADR 0035).

### 2. Cover is directional and read from the grid

After the centre sight check, sample five points on the target level as described in ADR 0040. Consider adjacent parts on the side toward the shooter. Within one horizontal cell there is no cover. Height contributes its usual bonus.

- A part crossing one sample gives half cover (−20). A solid wall crossing at least two gives full cover (−40). Props, glass walls and rubble always cap at half.
- Use the highest grade, then the most samples, then the first cell clockwise from east. Only this part absorbs a covered miss.
- Recompute from the grid on each shot. Rubble can absorb a miss without causing another release or property charge.

### 3. A miss goes somewhere

Only an uncovered miss takes a second draw.

- **Against a target in cover,** the miss hits the cover part that gave it (the best one). Cover wears down, and its owner's collateral goes up.
- **Against a target without cover,** the shot strays to one of the target's eight neighbouring cells, chosen on the seeded RNG. The shot is traced from the shooter toward that cell, and the first thing on the way, other than the target it missed, takes the damage: a wall or prop (and any city system inside it), a unit of either side, or a civilian.
- A stray that reaches a civilian is accidental harm (tactical.md, "Civilian harm"). A stray that reaches a squad unit is friendly fire.
- An off-map destination, an intervening floor or a path with no contact loses the shot.

The preview shows the selected cover or the distinct visible contacts along the eight paths. A contact can be closer to the shooter than the intended target. A stray deals the shot’s damage to a civilian. A survivor above zero HP can flee. At zero HP the civilian needs first aid.

### 4. Direct shots at terrain

Shift-click a visible wall, prop or control in the active agent’s arc and range. A legal shot uses the Standard AP cost and rolls once with the agent’s accuracy and distance modifiers. On a hit it uses the normal damage chain. A miss costs AP and makes noise. Melee against parts remains certain. Old `ShootPart` entries keep their automatic hit for replay. See [interactive terrain](0036-interactive-terrain-forced-movement-and-falling.md).

### 5. Watch (Guard in the interface)

`Command::Watch { unit }` spends the weapon's standard shot AP and ends the unit's turn. Until the unit's next turn starts, the first enemy that finishes a step in a cell the watcher can see (its front arc, the sight radius, within the weapon's range) draws one shot at `REACTION_PENALTY`. Then the watch ends. An unused watch expires without refund. Knockdown or incapacitation cancels it.

- The watched area is the unit's full front arc (the five directions it sees), not a narrower cone.
- Only enemy units trigger a watch. Civilians, the press and Windows that have not turned never do.
- A watch shot resolves after the triggering step and before the enemy's next one, and misses go somewhere as above. If the enemy survives, it continues its turn.
- Resolve multiple watchers by descending initiative, breaking ties by ascending unit ID. Recheck the mover and the map between reactions. A watcher that loses the opportunity keeps its shot.
- Facing matters here: the player aims a watch by turning the unit first, and an enemy that comes from behind is not seen.
- Enemies with guns can watch too. Drilled patrols do since 2026-12-24. Creatures do not shoot.

The AP is spent up front because of carryover. If an unused watch gave its AP back, watching would be strictly better than ending a turn, and every unit would end every turn on watch. Paying up front keeps a real choice between saving AP for a big turn and guarding now.

### 6. Gunfire raises scrutiny, not witnesses

The loudest act counts once per round. Shots raise scrutiny by 1 and blasts set the total to 2. Neither creates a witness. Civilians in earshot can flee (ADR 0025).

### 7. Prototype weapons

Before loadouts existed ([ADR 0024](0024-equipment-and-loadouts.md)), the prototype gave everyone a placeholder:

| Weapon | Who | AP | Damage | Accuracy | Optimal range | Max range |
| --- | --- | --- | --- | --- | --- | --- |
| Carbine | Squad | 2 | 4 | 75 | 5 | 8 |
| Pistol | One person on each section's patrol | 2 | 3 | 70 | 3 | 6 |

Built 2026-12-23. `ARMED_PATROL` (1) sets how many people on a generated section's patrol carry a pistol. From day 6 of a campaign it is the employer's kit instead ([ADR 0022](0022-enemy-gear-and-procurement.md)). The authored missions, the standalone studies and the Pump Street map keep unarmed enemies. Enemy fire follows the same rules as the squad's, so a miss can break property or hurt a bystander, and the noise and damage count towards the mission in the usual way.

Silt and Windows stay melee only, except that a Window keeps a gun it carried before turning and shoots it badly (ADR 0021, amended 2026-12-17). No weapon had ammunition or reloading when this was written. The cell carbine and the Garrison rifle now count their shots (ADR 0058).

**Unturned Windows (proposed).** A Window that has not turned is a civilian on the map. The proposal would let the squad shoot it. To everyone watching it is the agency shooting a civilian, so it counts as deliberate harm (tactical.md, "Civilian harm"), even though it was a horror.

Worked examples for the standard carbine with zero personal aim and proficiency (`RANGE_PENALTY` 5):

- 4 cells, no cover: 75.
- 7 cells, half cover: 75 − 2 × 5 − 20 = 45.
- 8 cells, full cover: 75 − 3 × 5 − 40 = 20.
- 8 cells, full cover, watch shot: 75 − 3 × 5 − 40 − 15 = 5, exactly the floor. An aimed shot from above in the open instead reaches 75 + 15 + 10 = 100, clamped to 95.
- 6 cells, half cover, shooting down from the office deck: 75 − 1 × 5 − 20 + 10 = 60.
- Watch shot at 3 cells, no cover: 75 − 15 = 60.

What that means for a fight: an enemy has 8 HP, so a carbine needs 2 hits. At 75 that is 2 / 0.75 ≈ 2.7 shots on average, about 5.3 AP, a turn and a half. Behind half cover (55) it is 2 / 0.55 ≈ 3.6 shots, about 7.3 AP, nearly two turns. A squad unit has 10 HP, so a pistol needs 4 hits. These are starting points for the first playtest, not tuned.

## Options considered

**How a shot is resolved**

1. **One percent roll, shown exactly, with misses that go somewhere** (recommended). Familiar from X-COM, and the preview stays exact, which the UX draft depends on. The stray rule keeps the city in the line of fire.
2. **Traced trajectories, as in the original X-COM and Apocalypse.** Accuracy is a spread, and every shot is a projectile that hits what it hits. The most physical and the richest in collateral, but the preview can only estimate the outcome, which breaks "the sim decides, the UI asks", and every shot becomes a geometry test case.
3. **No rolls** (Into the Breach style): shots always hit, and cover reduces damage instead. The most readable, with no bad luck, but misses never touch the city, so collateral from gunfire is only ever deliberate. The pressure of a stray shot near a water main is lost.

**Cover**

1. **Directional cover from neighbouring parts, read from the grid** (recommended). Gives ranged combat its own flanking, and destruction changes it.
2. **Cover as a property of the cell** (protected from every side). Simpler, but there is no reason to move around a target.
3. **No cover rule,** only line of sight and stray physics. Fewest rules, but rubble's "low cover" in ADR 0004 means nothing, and positioning matters less.

**Reaction fire**

1. **Watch: pay the shot's AP now, lost if unused** (recommended). One clear decision per turn: guard or save.
2. **Watch with the AP refunded as carryover if unused.** Kind, but watching becomes free, so it is always right.
3. **Apocalypse style: any unit holding carried-over AP reacts automatically.** Joins carryover and reaction neatly, but it takes the decision away, makes saved AP do two jobs, and fills enemy turns with interruptions.
4. **No reaction fire in the prototype.** The least work, but individual initiative then gives the player no way to answer an enemy that moves between two squad turns.

## Consequences

- **Rolls.** Replay supplies the hit and, if needed, the stray contact. Several watchers can each draw during a single move.
- **Units.** A weapon is part of the unit. Active watches contribute to the state hash.
- **Line of fire.** Sight and stray shots use the same integer traversal. Their stopping rules differ for people, props and steam.
- **Civilians.** Deliberately targeting an unturned Window would require a separate command.

- **Golden values move.** The squad's and the pump-station enemies' weapons change the prototype's play and its golden replay; melee-only scenarios stay as they are.
- **Previews and log.** The UX draft's "waiting on rules" entries become buildable: hit chance with its parts (accuracy, range, cover, reaction), cover icons on hovered cells, what a miss could hit, a watch icon and its arc. Callouts would read "Miss", "Hit cover" and "Stray: hit water main", never a number.
- **Tests.** Scenario tests for cover from each side, cover lost when its wall breaks, a miss against cover damaging that cover, a stray hitting a wall and a civilian, watch triggering once and never on a civilian, and a property test that the hit chance stays within 5 to 95.

## Review (2026-12-15)

Clement confirmed three choices on 2026-12-15:

- **The roll model:** one percent roll per shot, shown exactly, with misses that go somewhere (option 1 under "How a shot is resolved").
- **Strays hit anyone:** a stray can hit civilians (accidental harm) and the squad's own units (friendly fire), not only map parts.
- **Height gives a bonus:** a shooter on a higher level than its target gets `HEIGHT_BONUS` (10) to hit. The value is a placeholder; whether height also ignores half cover is still open.

Clement also accepted these on 2026-12-15:

- **Clamp:** every shot's chance stays between 5 and 95.
- **Height does not cancel half cover;** the bonus alone is enough for now.
- **Watch covers the full front arc.**
- **Unturned Windows can be shot,** and it counts as deliberate civilian harm.
- **No ammunition or reloading** in the prototype.

## Roll source resolved in ADR 0040

Keep ADR 0019's random draws in replay. An accepted unit shot takes one hit draw and only an uncovered miss takes a direction draw. New direct map shots take one hit draw. Refused commands and legacy map shots consume neither. Original recordings keep the previous cover and miss rules.

## Proposed amendment (2026-12-17)

[ADR 0028](0028-rules-consistency-fixes.md#implementation-status) records the adopted civilian damage and harm costs.

## Built (2026-12-17): gunfire scrutiny

Section 6 is built. The first shot raises scrutiny at once. A later blast adds only the difference up to 2. A refused shot adds nothing. See ADR 0035 and the gunfire and tank tests.

## Proposed amendment (2026-12-17): bulk, loudness and heavy weapons

ADR 0024's loudness rule is implemented for gunfire and explosions. Bulk and the heavy gun are built too ([ADR 0058](0058-more-gear-from-every-faction.md)).
