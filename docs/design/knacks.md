# Knack catalogue

[Design guide](README.md) · [Progression](soldiers.md) · [Playable knacks](#playable) · [Early ideas](#early-ideas)

There are twenty-two knacks. Open **B → Knacks** at headquarters to see each agent’s progress on three pages: combat, fieldwork, then streetcraft. Returning agents keep the first three knacks they earn, and [one uncanny knack](#how-many-each-agent-keeps) beside them. Each takes effect automatically on the next deployment. See [soldier progression](soldiers.md#knacks-phase-4b) for credit, restarts and the last slot.

## Playable

### Combat

| Knack | Career milestone | Effect |
| --- | --- | --- |
| Quickdraw | 6 direct Quick hits | The first Quick each activation costs 0.5 AP less. A miss uses the discount. Delaying preserves whether it was used. |
| Sentinel | 4 direct Guard hits | One Guard order allows two reactions on separate qualifying steps. A miss uses one reaction. |
| Spotter | 6 spotting assists | Mark new contacts automatically. Allies gain 10 percentage points on eligible shots. A lost contact leaves its last observed cell marked. |
| Deadeye | 6 direct Aimed hits | Halve the Aimed cover penalty from 20 to 10 or 40 to 20 percentage points. |
| Anatomist | 2 direct Aimed hits on exposed, working Stoker heat organs | Standard hits can also disable an exposed organ. |
| Steady | 5 direct hits on enemies while [kneeling](../decisions/0052-kneeling.md) | Kneeling and standing cost nothing. |
| Knifework | 6 knife hits on enemies | The knife ignores armour points. The armour is left as it was. |

### Fieldwork

| Knack | Career milestone | Effect |
| --- | --- | --- |
| Medic | 3 successful stabilisations | The usual 2 AP rescue immediately revives the patient at 1 HP. Recovery still takes two days. |
| Usher | 6 civilians reach exits on this agent’s orders | An adjacent evacuation order for 1 AP also reaches civilians the agent can see within two cells on the same floor. Press and people already evacuating are excluded. |
| Bearer | 3 people carried to an exit, agents or civilians | Use the sidearm, knife or baton while carrying someone. The main weapon still needs both hands. |
| Breacher | 3 breaching charges set off | A charge breaks only the part it is on and hurts nobody beside it. |
| Quiet hands | 3 enemies restrained | One baton hit knocks out a single-tile enemy who neither sees the squad nor has a lead on it. |
| Bouncer | 4 enemies shoved | A shove that lands also leaves the enemy prone. |
| Breakfall | 3 times knocked over or down | Land as if from one storey fewer, in damage as well as posture. A push or blast that leaves others prone leaves them standing, and one that knocks others down leaves them prone. A shock from live water still knocks them down. |

### Streetcraft

Clement’s shortlist of 2026-12-25. Six of these add an order to the context menu (right-click or **Enter** on a tile), which only an agent with the knack sees.

| Knack | Career milestone | Effect |
| --- | --- | --- |
| Guardian | 3 colleagues stabilised or picked up in an enemy’s sight | Swap places with an adjacent colleague for 1 AP, even one who has already acted. |
| After You | 3 steps of the mission’s task done after delaying | When delaying, choose who to act straight after. |
| Scrambler | 5 deliberate drops | Climb onto an adjacent floor one level up for 2 AP, without stairs. |
| Judo | 3 enemies shoved into something or off a ledge | Shove to either side or diagonally ahead, as well as straight. The cost and hit chance stay the same. |
| Load Bearer | 3 collapses seen | See what holds up the floors in view, without aiming at it. |
| Discretion | 3 missions won against a horror with no witnesses | Send an adjacent civilian into shelter for 1 AP. |
| Press Liaison | 3 missions won with a news crew present and unhurt | Ask an adjacent news crew to follow the agent for one round, for 1 AP. They still report what they see. |
| Borrowed Eyes (uncanny) | 3 missions in which a turned Window watched the agent | While a Window watches the agent, glimpse where its friends are. |

### How many each agent keeps

The first three ordinary knacks stay permanent, so a career shapes the agent. A fourth slot takes one uncanny knack, something the horror taught, earned separately. Knacks are never swapped. Ordinary slots can fill early, which is accepted for now. Borrowed Eyes is the only uncanny knack so far. The [unsettling veterans](#unsettling-veterans) ideas would share its slot.

Each symbol appears beside the name at headquarters and in relevant tactical previews. Quickdraw uses a bolt, Sentinel a shield, Medic a cross, Usher an exit arrow, Spotter an eye, Deadeye an Aimed target over cover, Anatomist a heart with a pulse, Steady an agent aiming from one knee, Knifework a knife, Bearer an agent with someone in their arms, Breacher a blast through a wall, Quiet hands an open hand, Bouncer someone pushed off their feet and Breakfall a fall that ends in a crouch. Guardian is a shield around two arrows, After You a figure with two arrows, Scrambler someone climbing onto a ledge, Judo a push that turns aside, Load Bearer a column under a floor, Discretion someone behind a wall with an eye on the far side, Press Liaison a camera and an arrow, and Borrowed Eyes an eye within an eye.

An exposed organ counts once, including when the hit defeats the Stoker. The same hit also counts toward Deadeye if a slot remains. If both milestones would fill the last slot, Anatomist takes it. [Research](research.md#heat-organ-study) gives everyone early discovery. Each agent still earns Anatomist individually.

A spotting assist goes to the first agent who sees an enemy if a teammate damages it by the end of the next round. Each enemy counts once. The mark expires when the scout next activates in a later round. Try it in the [Stoker study](enemies.md#stoker-field-study).

[ADR 0037](../decisions/0037-campaign-soldiers.md) records the rules. The thresholds of the second seven (Steady, Knifework, Bearer, Breacher, Quiet hands, Bouncer and Breakfall) and of all eight streetcraft knacks are first guesses that no playtest has tested. The simulation defines the [milestones and slot limit](../../crates/sim/src/soldiers/knacks.rs).

### How the second seven work

- **Breacher.** Whatever the broken part releases or holds up still follows: a pipe leaks, a beam drops its floor. The charge is as loud as any other and costs the same scrutiny. The placer decides, so the charge stays shaped if they are knocked out before it goes off.
- **Quiet hands.** A shot or another noise that gives the enemy a lead ends the chance. 2×2 bodies need the usual blows. The victim can be restrained as after any knockout.
- **Knifework.** Hits with a knife count, blows with a baton or bare hands do not. A [Bulwark](enemies.md)’s plates still stop a blow from the front.
- **Steady.** Reactions on Guard count. Strays do not. Walking off a knee is free too.
- **Bouncer.** The shove still has to be possible: [heavy bodies and heavy armour](tactical.md) resist it as before.
- **Breakfall.** The agent earns it by going down, so a rough mission teaches it.

### How streetcraft works

- **Guardian.** Both people must be on their feet, side by side on one floor. The colleague keeps their turn and AP, but stands up if they were kneeling. Both can be shot at by anyone on Guard as they move.
- **After You.** Delaying normally sends someone to the end of the round. This agent can pick any unit still waiting, enemies included. A step is an enemy down on a combat contract, a person brought out or sent to an exit on a rescue or evacuation, and a stage of the work on the others.
- **Scrambler.** The space above the agent has to be open, and the floor beside it free. A rail is no obstacle. It does not work while carrying someone.
- **Judo.** Never back towards the agent. Whatever stops an ordinary shove stops this one, and it counts towards Bouncer too. If a shove into something would fill the last slot with either, the agent learns Judo.
- **Load Bearer.** Orange corners mark a support the floor above falls without. Blue corners mark one that shares the load. Only parts in view are marked, and floors nobody has seen are left out.
- **Discretion.** The civilian moves out of sight of the nearest enemy the squad can see and stays calm there, whatever happens nearby. They ignore the order if they are down, already leaving or with the press. The deed only counts on missions where the squad met a horror, so a quiet case teaches nothing.
- **Press Liaison.** The crew comes to within two tiles, then goes back to its own business after the round. A crew already following cannot be asked again.
- **Borrowed Eyes.** The marks show where enemies stand. They give no sight, so nobody can shoot by them. Nothing in the game explains why it happens ([ADR 0051](../decisions/0051-unexplained-horror.md)).

Every deed counts for the agent who did it. Collapses, being watched and the two mission-long deeds count for everyone they apply to.

The [Morning Shift](opening-chapter.md) keeps its original rules, so its deeds count only towards the first seven.

## Early ideas

Clement sent these ideas on 2026-12-25 with the eight that became [streetcraft](#streetcraft). None below is built, and every milestone is provisional. They aim at movement, teamwork, the environment and the strange things veterans learn about the horror, because shooting is well covered. A good one makes a player think “I really wish I’d brought Mara on this mission.”

### Movement and positioning

| Knack | Earned by | Ability |
| --- | --- | --- |
| Catfoot | Complete 3 infiltrations as courier | Pass through doors and over rubble silently. |
| Slipstream | Follow allies through 6 contested doorways | Follow an adjacent ally one tile when they move, once per round. |
| Sidestep | Evade 5 melee attacks | After an enemy misses in melee, optionally step into a free adjacent tile. |

Clement’s version of Breakfall, landing as if from one storey fewer, is part of the [playable one](#fieldwork).

### Teamwork and rescue

| Knack | Earned by | Ability |
| --- | --- | --- |
| Fireman’s Lift | Carry 3 casualties to safety | Pick someone up as part of movement. Bearer already uses this deed. |
| Relay | Extract 3 casualties | Pass a carried casualty directly to an adjacent agent. |
| Second Pair of Hands | Assist with 3 recoveries | Help an adjacent colleague with a lengthy interaction by contributing your own AP. |
| Last One Out | Be the final agent extracted on 3 successful missions | Extract an adjacent downed colleague when leaving the map. |
| Stay With Me | Stabilise 3 patients on their final bleeding turn | Keep an adjacent casualty from bleeding out while you remain beside them. |

### Using the city

| Knack | Earned by | Ability |
| --- | --- | --- |
| Plumber | Stop 3 active floods | Temporarily seal a broken pipe at the rupture. |
| Live Wire | Isolate 3 electrical hazards | Restore an isolated circuit from a nearby connected fitting. |
| Doorman | Close a door between an enemy and an ally 5 times | Close a door behind you as part of passing through it. |
| Furniture Mover | Reposition cover in 3 different missions | Pull movable cover towards yourself, including while retreating. |
| Locksmith | Open 4 secured routes | Open a locked door over two uninterrupted turns without damaging it. |
| Improviser | Complete 4 objectives using environmental controls | Operate a damaged control once before it fails permanently. |

### Crowds and secrecy

Someone should be able to become an exceptional Bureau agent without ever being a good shot.

| Knack | Earned by | Ability |
| --- | --- | --- |
| Familiar Face | Evacuate 8 civilians | Persuade frightened civilians to follow the agent instead of fleeing independently. |
| Traffic Warden | Evacuate civilians through 3 different exits | Specify which exit civilians should use. |
| Steady Voice | Rescue 4 panicking civilians | Calm a nearby group, interrupting the spread of panic for one round. |

### Close encounters

| Knack | Earned by | Ability |
| --- | --- | --- |
| Follow-through | Cause 4 enemy collisions | Advance into the vacated tile after a successful shove. |
| Wrestler | Restrain 4 captives | Grapple an adjacent eligible enemy. Neither can move until released. |
| Counterweight | Survive 3 instances of forced movement | Brace against an adjacent solid wall to resist displacement. |
| Opportunist | Land 5 flanking melee hits | Make a reaction attack when an adjacent enemy voluntarily moves away. |

Clement called the first of these Bouncer. The [playable Bouncer](#fieldwork) keeps that name, so “Follow-through” is a placeholder.

### Unsettling veterans

Introduce these gradually. The player should wonder what their agents have become accustomed to, and nobody at headquarters can explain it.

| Knack | Earned by | Ability | Settle first |
| --- | --- | --- | --- |
| Water Reader | Survive 3 encounters with Silt | See ripples on the flooded tiles unseen Silt moved through last round. | |
| Cold Reader | Witness 3 Windows turn | Recognise when a visible civilian has witnessed enough to turn at round end. | [ADR 0021](../decisions/0021-windows-turning-and-shared-sight.md) hides who is a Window until the [autopsy](research.md) reveals it. This knack would give one agent part of that early. |
| Heat Sense | Survive 3 Stoker encounters | See the silhouette of a Stoker through its own steam. | |
| Matador | Escape 3 marked Vatborn haymakers | When the haymaker resolves, step into the space the Vatborn vacated. | |
| Undertow | Strand 3 Silt on dry ground | Identify the nearest water route each visible stranded Silt is likely to take. | |
| Bad Feeling | Return from 3 missions involving exposure | Receive a warning when entering a room with an unseen horror. No location or identity. | Mental exposure is not built. |
| Déjà Vu | Encounter Afterimages repeatedly | Briefly see where an Afterimage was before it became perceptible. | Afterimages are not built. |

### Shared knacks

Two particular agents earn these together, building on [shared service memories](relationships.md). Clement would keep them outside the individual slots at first, since both people have to deploy together and survive.

| Knack | Earned together by | Ability |
| --- | --- | --- |
| Leapfrog | Repeatedly advancing while the other Guards | One can move through the other’s position. |
| Old Routine | Completing 5 missions together | Exchange initiative positions at the start of a round. |
| I Owe You | Each saving the other’s life | When one goes down, the other may immediately spend banked AP moving towards them. |
| Double Act | Restraining 3 captives together | One can restrain an eligible enemy the other is grappling. |
| Without a Word | Completing 3 infiltrations together | Signal the other to operate an adjacent control, spending the partner’s AP. |
