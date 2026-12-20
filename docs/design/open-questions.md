# Open questions and risks

## Open decisions: the index

Every decision record that is still proposed, or accepted with a part still open. The status
is read from each ADR's own status line; the record stays the authority. Built versus designed
is tracked in [implemented.md](implemented.md). The gates check that every ADR is either
tracked there or waived, but not that this index is complete: add a row when a proposal lands.

| ADR | Title | Still open | Needs |
| --- | --- | --- | --- |
| 0010 | Surfaces | Oil, foam and gas leaks (2026-12-17 amendment) | Decide after the prototype |
| 0015 | Minimal city layer | Whole record proposed | Accept or change the placeholder districts and clock |
| 0016 | Research web | Revelation case boards | Playtest, then decide whether acts are gated by research |
| 0017 | Bases | Whole record proposed | Accept or change the headquarters and outposts model |
| 0018 | Non-human enemy roster | Whole record proposed | Accept the roster before any creature is built |
| 0019 | Facing and sight arcs | Blind reactions and tuning | Playtest 80% front and 100% flank odds |
| 0020 | Silt | Spawning and swarm pacing | Decide when and how many Silt spawn |
| 0021 | Windows | Status proposed; keep-what-it-carried amendment | Accept the Window rules and the loadout amendment |
| 0022 | Enemy gear | Whole record proposed | Accept the gear sources and procurement costs |
| 0023 | Ranged combat | Enemy AI choosing Guard, heavy weapons and bulk | Review separately from implemented Guard, shot modes, cover, strays, map shots and noise |
| 0025 | Civilians flee | Proposed amendment (Muffled row, ADR 0024) | Accept the Muffled row |
| 0026 | Tanks and blasts | Oil tanks, barrels, leaks (2026-12-17 amendment) | Decide after the prototype |
| 0027 | Unconscious and captives | Campaign agents implemented under ADR 0037 | Review civilian HP, non-lethal actions and captives |
| 0028 | Consistency fixes | Horror classification and accidental injury costs adopted in ADR 0035 | Hearing implemented under ADR 0038. Review civilian HP and the remaining proposals |
| 0029 | Soldier progression | Aim, toughness and mode proficiency implemented under ADR 0037 | Playtest growth and recovery before adding reflex and knacks |
| 0030 | Art direction | Proposed; palette and visual choices | Accept the direction, then the palette |
| 0040 | Tactical targeting | Phases 4B and 4C | Test earned knacks and research revealing components on large creatures |

Proposal status and implementation status are tracked separately. See [the rules ledger](implemented.md) for coverage.

## Story and design questions

**Open questions**

- [Campaign pressure](../decisions/0038-campaign-pressure.md) needs human playtests of debt, public knowledge and missed cases. Can players explain why an enemy came looking for them?

- [ ] Working title. Candidates: Borrowed Daylight (no direct match found), Sightline (several existing games use it). City and faction names are agreed for now (see [The city](world.md#the-city) and [Factions](factions.md)).
- [ ] Names for the other enclaves, and the faction liaisons.
- [ ] Whether general AI exists. Option: the founders banned thinking machines, since understanding minds become the sleeper's eyes; tidy, but adds a rule and may feel derivative.
- [ ] District names and count (about 7 proposed), and which faction owns each.
- [ ] Whether research or events gate the acts. Leaning toward research: revelation case boards could gate the acts, with calendar anchors dropping key clues so players do not stall (proposed, see [Research structure](story.md#research-structure), ADR 0016). Needs playtesting before it is decided.
- [ ] How a case board shows links and limits them, and how many false leads it allows.
- [ ] Whether the headquarters can be raided, and whether outposts speed response in their districts (ADR 0017).
- [x] Who controls the dome in act 3: the agency, by its dormant charter (see [Who controls the dome](story.md#who-controls-the-dome)).
- [x] What powers the Veil: the tap, as a bridge that became permanent; severing it drops the Veil unless it is replaced first (see [What powers the Veil](story.md#what-powers-the-veil)).
- [ ] Campaign length in in-game days, which sets where the calendar anchors fall and whether a second natural Dimming occurs (see [Station Zero](story.md#station-zero)).
- [ ] Whether to add a real-time tactical mode later (Apocalypse offered both); missions are turn-based for now.
- [ ] What losing looks like: the agency defunded, the cover-up collapsing, or the city falling.
- [ ] Endings: refine the four ending families and which factions back each.
- [ ] How mental exposure works mechanically.
- [ ] Soldier progression (ADR 0029, proposed): whether three stats and threshold knacks feel earned in play, whether researched catch-up is enough for late recruits, unlearning knacks, and whether recruit backgrounds carry politics (see [soldiers.md](soldiers.md)).
- [ ] AP numbers: pool size, recovery per turn and the carryover cap.
- [ ] Equipment (ADR 0024, accepted): stun and restraint gear for captives, heavy weapons (bulk, loudness and no adjacent shots proposed 2026-12-17 in an ADR 0024 amendment), a cheaper sidearm shot once magazines exist, and what a faction learns from gear the squad left behind (see [equipment.md](equipment.md)).
- [ ] How the squad withdraws from a mission (ADR 0024 recovery and ADR 0027 downed units depend on it).

**Risks**

- **Act 1 pacing.** If early missions run long, they may feel like ordinary police work before the horror arrives. Needs playtesting.
- **Simulation scope.** A city where factions act on each other and systems have knock-on effects is expensive to build and balance. Decide early how deep the simulation goes.
- **Two games in one.** A deep political layer can pull attention from the tactical core. Every political system should feed into missions.
