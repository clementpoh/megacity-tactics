# 0023: Ranged combat, cover and watch (provisional)

- Status: proposed (every open question answered by Clement on 2026-12-15; see "Review" at the end)
- Date: 2026-12-15

Numbers in this record are tunable placeholders in named constants. Changing a number needs no new ADR: change the constant and update the number here. A new or amended ADR is needed only when a rule changes.

## Context

Every attack today is melee: an adjacent unit, 2 AP, 4 damage, and `BASE_HIT_CHANCE` pinned at 100, so every attack lands (ADR 0019). The design already assumes guns: "shooting, throwing and interacting with objects have varied costs" (tactical.md, Actions), "any map part can be targeted directly, so the squad can shoot a water main", rubble is "low cover" (ADR 0004), and ADR 0012 lists "gunfire in public" as a source of scrutiny. ADR 0022 says people escalate by gear and that each gear step adds a verb, so the first verb, shooting, needs rules before any gear can be built. The UX draft (PR 19) lists hit chance, cover, ranged attacks and overwatch as "waiting on rules".

What the rules have to fit:

- **Sight.** Line of sight (ADR 0007), a shared radius of 8 (ADR 0013), front arcs of five directions (ADR 0019), steam blocking sight (ADR 0010).
- **The map.** One part per cell: a wall or prop fills its cell, rubble is standable. Parts have HP, a material, an owner and sometimes an embedded system.
- **Politics.** A shot that misses in a city lands somewhere, and that somewhere belongs to someone. This is the game's distinctive part, so it should be on the screen, not abstracted away.
- **Readable previews.** The UX draft's rule: every preview comes from the same sim call the command uses, so the preview can't disagree with the result.
- **Clement's rulings so far.** The flank bonus is for melee only, not ranged (ADR 0019). No floating damage numbers; exact numbers live in the combat log (PR 19). Accuracy will later come from unit stats.

## Decision (proposed)

### 1. A shot is one percent roll, shown exactly

`Command::Shoot { unit, target }` makes one roll on the seeded RNG against the shot's hit chance, out of 100. The number the preview shows is the number the roll uses: no hidden bonuses, no streak protection, no "fudging" on any difficulty, because a mission must replay exactly from its seed and log.

```text
hit chance = weapon accuracy
           - RANGE_PENALTY per cell beyond the weapon's optimal range
           - the target's cover against this shooter (0, 20 or 40)
           - REACTION_PENALTY if this is a watch shot (15)
           + HEIGHT_BONUS if the shooter stands on a higher level than the target (10)
           (+ the unit's aim, later)
clamped to MIN_HIT..=MAX_HIT (5..=95)
```

Range is counted the same way as sight: the greater of the x and y distance. **Height:** a shooter on a higher level than its target gets `HEIGHT_BONUS` (10), whatever the difference in levels; a shooter below its target gets no penalty. Cover still counts as usual: height does not cancel half cover.

**No shot is certain.** A shot's chance is clamped to `MIN_HIT`..=`MAX_HIT` (5 to 95), so heavy cover never makes a shot pointless and point-blank can still miss. Melee keeps its own rule (base 100, ADR 0019). Damage is fixed per weapon; the only randomness is whether the shot hits and where a miss goes.

**Who can shoot what.** The shooter must see the target itself: its own line of sight, its own front arc and the sight radius (ADR 0013, 0019). Squad-wide sight is not enough ("squad sight" could be a later perk). A weapon's maximum range is at most `SIGHT_RADIUS`. Steam blocks a shot as it blocks sight, except between adjacent cells. Shooting faces the shooter toward the target at no extra cost, like any attack (ADR 0019), but a target behind the shooter is not visible, so the shooter must turn first (half an AP).

**Melee stays as it is.** Melee keeps its 100 base, its flank bonus and its 4 damage. A unit next to an enemy can choose melee or a shot. Melee is the sure, close, risky option; shooting is the safe, uncertain one.

### 2. Cover is directional and read from the grid

A target has cover from a shooter when a neighbouring cell on the shooter's side holds a part:

- **The shooter's side** is the direction from the target toward the shooter and the two directions either side of it (three of the eight neighbours, so a corner counts).
- **Full cover (−40):** a wall of concrete, metal or wood.
- **Half cover (−20):** a prop, rubble, or a glass wall.
- The best cover counts; cover does not stack.
- **No cover against an adjacent shooter**, since nothing stands between them.

Cover is not stored. Each shot reads it from the grid, so when a wall is destroyed the cover is gone at once, and when a wall becomes rubble, full cover becomes half cover. Flanking a covered target for a ranged attack means getting to a side its cover does not face. The target's facing does not matter to a shot (the flank bonus stays melee only, per Clement).

### 3. A miss goes somewhere

A miss is not nothing. It is resolved with a second roll:

- **Against a target in cover,** the miss hits the cover part that gave it (the best one). Cover wears down, and its owner's collateral goes up.
- **Against a target without cover,** the shot strays to one of the target's eight neighbouring cells, chosen on the seeded RNG. The shot is traced from the shooter toward that cell, and the first thing on the way, other than the target it missed, takes the damage: a wall or prop (and any city system inside it), a unit of either side, or a civilian.
- A stray that reaches a civilian is accidental harm (tactical.md, "Civilian harm"). A stray that reaches a squad unit is friendly fire.
- If nothing is in the way, the shot is lost.

The preview lists what a miss could hit, from the same sim call: the cover part, or the contents of the eight cells around the target ("Miss may hit: Watershed wall (water main), 1 civilian"). This is the political preview applied to a gunfight.

### 4. Shooting the map always hits

`Command::ShootPart { unit, at }` targets a wall or prop the shooter can see. A part does not dodge, so the shot always hits, for the weapon's damage. This is how the squad bursts a main from range, as the design doc promises. The preview already planned for breaking parts (PR 19) applies unchanged.

### 5. Watch: pay for the shot now, fire in the enemy's turn

`Command::Watch { unit }` spends the weapon's shot AP and ends the unit's turn. Until the unit's next turn starts, the first enemy that finishes a step in a cell the watcher can see (its front arc, the sight radius, within the weapon's range) draws one shot at `REACTION_PENALTY`. Then the watch ends. If nothing triggers it, the AP is gone; it does not carry over.

- The watched area is the unit's full front arc (the five directions it sees), not a narrower cone.
- Only enemy units trigger a watch. Civilians, the press and Windows that have not turned never do.
- A watch shot resolves after the triggering step and before the enemy's next one, and misses go somewhere as above. If the enemy survives, it continues its turn.
- Facing matters here: the player aims a watch by turning the unit first, and an enemy that comes from behind is not seen.
- Enemies with guns can watch too, once their AI does it. Creatures do not shoot.

The AP is spent up front because of carryover. If an unused watch gave its AP back, watching would be strictly better than ending a turn, and every unit would end every turn on watch. Paying up front keeps a real choice between saving AP for a big turn and guarding now.

### 6. Gunfire raises scrutiny, not witnesses

A round in which any shot is fired adds `GUNFIRE_ROUND` (1) to mission scrutiny, once per round, the way burning fire already does (ADR 0012). Gunfire never makes a witness and does not make civilians flee on its own (ADR 0008); what a stray hits may (a burst main, a hurt civilian). (Superseded for fleeing by ADR 0025, agreed 2026-12-16: civilians who hear a shot within `GUNFIRE_RADIUS` flee.)

### 7. Prototype weapons

Until loadouts exist (ADR 0022), the prototype gives everyone a placeholder:

| Weapon | Who | AP | Damage | Accuracy | Optimal range | Max range |
| --- | --- | --- | --- | --- | --- | --- |
| Carbine | Squad | 2 | 4 | 75 | 5 | 8 |
| Pistol | Pump-station enemies | 2 | 3 | 70 | 3 | 6 |

Silt and Windows stay melee only, except that a Window keeps a gun it carried before turning and shoots it badly (ADR 0021, amended 2026-12-17). No weapon has ammunition or reloading in the prototype.

**Unturned Windows.** A Window that has not turned is a civilian on the map, and the squad may shoot it. To everyone watching it is the agency shooting a civilian, so it counts as deliberate harm (tactical.md, "Civilian harm"), even though it was a horror. Worked examples for the carbine (`RANGE_PENALTY` 5):

- 4 cells, no cover: 75.
- 7 cells, half cover: 75 − 2 × 5 − 20 = 45.
- 8 cells, full cover: 75 − 3 × 5 − 40 = 20.
- 8 cells, full cover, watch shot: 75 − 3 × 5 − 40 − 15 = 5, exactly the floor. With these placeholder numbers no carbine shot goes below 5 or above 85 (75 + 10 from height), so the clamp only starts to matter once unit aim or new penalties are added.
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

- **Rolls.** ADR 0019 says `Battle` never draws a number: `replay::apply` decides the hit and passes it in. One command can now need several rolls (a move that triggers a watch shot that misses and strays), so `replay::apply` would pass a narrow roll source, drawing from the seeded RNG in a fixed order, into `Battle::apply` instead of a decided boolean. This amends that line of ADR 0019 and needs a boundary test that `Battle` cannot reach the RNG any other way.
- **Units need a weapon.** `Unit` gains a weapon (a small enum for now, data later), and a watch flag that the state hash covers.
- **Line of fire.** `los` needs a variant of `has_line_of_sight` that returns the first part, unit or civilian on the line, for strays. Sight and fire must use one trace so they can never disagree.
- **Civilians can be hit and shot.** Today civilians have no HP, and no command can target one; shooting an unturned Window needs a command that targets a civilian. The proposed minimum: a civilian struck by a stray is wounded, flees, and counts as accidental harm on the results screen. That extends ADR 0008 when built.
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

## Deferred (2026-12-16): the roll source

Phase 2 keeps ADR 0019's rule that `Battle` draws no number: the shot's roll is drawn in `replay` and passed in as a decided boolean, as melee's is. Strays (phase 3) need a second roll inside one command, which the ADR's "Rolls" consequence would let `Battle` draw from a narrow seeded source. That amends ADR 0019 and needs a boundary test that `Battle` cannot reach the RNG any other way.

Decided for now: keep `Battle` RNG-free and roll strays in `replay` too, if that is enough. Come back to this before phase 3, and decide whether to widen `Battle`'s roll source or keep the single-roll boundary.

The record stays proposed until Clement merges it.

## Proposed amendment (2026-12-17)

ADR 0028 (proposed) amends this record: section 2 (a civilian who is hit goes down) and 3 (what civilian harm costs). Until it is accepted, the text above stands.

## Built (2026-12-17): gunfire scrutiny

Section 6 is built: `scrutiny::GUNFIRE_ROUND` (moved from `ranged`) is added when the first shot of a round is fired, by either side, so the HUD shows it at once; later shots that round add nothing. Explosions count as that round's gunfire too (ADR 0026). A refused shot was never fired and adds nothing; melee is quiet. Tests in `crates/sim/tests/gunfire.rs`.

## Proposed amendment (2026-12-17): bulk, loudness and heavy weapons

ADR 0024's proposed amendment of 2026-12-17 (bulk, loudness and heavy weapons) amends this record too: heavy weapons cannot shoot an adjacent target (section 1), and gunfire scrutiny per round follows the loudest shot or blast (section 6). Until it is accepted, the text above stands.
