# 0037. Campaign soldiers

- Status: accepted for the prototype
- Date: 2026-12-20

## Why keep a roster?

A mission can finish with the Bureau ahead politically and short of people for tomorrow. An agent's identity must survive a change of deployment slot, a restart and a save. This implements the squad rescue rules in [0027](0027-unconscious-bleeding-out-and-captives.md) and the first growth paths in [0029](0029-soldier-progression.md).

## Decision

The campaign owns the roster in joining order. Mara, Ivo, Nell and Sol start ready. Headquarters offers the next green recruit. A hire costs funding immediately and spends no day. The candidate advances after hiring, and the daily rotation skips unclaimed earlier candidates. Names are placeholders. A permanent service ID distinguishes names when the pool repeats.

Launch suggests the first ready agents up to field strength. [ADR 0048](0048-bureau-personnel.md) allows the player to change that lineup before deployment. One ready agent is enough. A refusal leaves the incident, clock and seed intact. Replacements can deploy immediately. A ready starter returning from recovery regains their place in joining order. There is no room prerequisite for hiring, so a wiped team can rebuild from daily grants. [ADR 0038](0038-campaign-pressure.md) also lets a wiped team with less than 40 accept a Senate recruit in return for standing and the next victory payment.

A lethal hit drops a deployed agent to zero HP, clears AP and Watch, and ends their current activation if active. The body holds its cell. A down agent cannot see, hold the seal, visit an objective or keep a battle running. Enemies seek standing agents. Further lethal damage kills a down agent. Burning shortens the time left instead ([ADR 0028](0028-rules-consistency-fixes.md#implementation-status), 2026-12-24). Adjacent rescue uses the same open-corner rule as melee. Stabilising switches the timer to unconsciousness. The agent stands at the end of the last skipped activation and acts on their next turn.

On fresh campaign dispatches, the Last Tram and the Morning Shift search, the active agent may extract for 0 AP at an exit. Remove their turn and sight but retain wounds and earned credit. A living agent left on contested ground is missing. A standing agent with no standing enemy can finish immediately and recover all living colleagues. The same recovery applies on a final departure from a clear section. Confirm departures, recovery and abandonment before recording an order.

An adjacent agent can pick up one downed colleague for 1 AP. Carrying occupies both hands, doubles movement and lift costs and leaves bleeding active. The patient can receive first aid but cannot wake on the carrier. Set down on an adjacent clear tile for 1 AP or extract together. If the carrier falls prone, is knocked down or dies, the patient stays where the carrier fell. A shared tile still exposes each occupant once to area damage.

The campaign keeps missing people in service order within each incident, oldest incident first. On a later deployment in the district, place the first unresolved case on a reachable free tile as a stable patient with no activation. Recovery restores the original identity and prior skills even if replacements filled the hiring limit. A confirmed death closes the case. Otherwise an unresolved case stays open. Earlier journals without individual extraction retain their old settlement rules.

Everyone brought home after going down needs recovery, including an agent who woke during the mission. Death permanently removes a soldier. Other survivors are ready next day. HP resets at deployment.

Only a completed debrief awards growth, exactly once. Surviving deployed agents gain toughness. Ranged hits that damage standing enemies count toward aim, including reactions and stray hits on enemies. Melee, misses and damage to friends, civilians or property give no credit. One unpaired hit carries forward until the mission or career cap is reached. Extra hits at the cap are discarded. Aim enters the preview and roll before the final probability clamp. Growth leaves AP unchanged, apart from [Veteran AP training](#veteran-ap-training). Reflex adds to initiative, from a starting bonus (ADR 0048) and from [Guard hits and enemy melee misses](0029-soldier-progression.md#reflex-2026-12-25) since 2026-12-25.

## Phase 4A. Mode proficiency

Credit the agent who directly damages a standing enemy with Quick, Aimed or a Guard reaction. Each such hit adds one percentage point to that mode only, subject to independent mission and career limits. Crediting the intended hit rewards the chosen action. A stray keeps the existing Aim rule. Standard has no separate proficiency. The same debrief that awards Aim settles proficiency for returning agents and discards excess credit.

The preview and roll use the current deployment's bonuses. They add the matching proficiency before the final clamp. Cost, damage, miss resolution, reaction penalty and initiative are unchanged. The roster shows the three individual totals and the report shows each increase and the resulting total.

## Phase 4B. Knacks

Keep career deed counts per agent. Each milestone automatically fills one of three permanent slots. Process deeds in simulation order so the first completed milestone takes the last slot. Stop counting when all three are filled. Count every qualifying deed independently of the mode proficiency limits. The deployment snapshot supplies abilities throughout a mission. Only returning agents keep their new counts at debrief. Restarting restores the snapshot. This keeps the existing controls and lets an agent's role emerge from play.

- **Quickdraw** takes six direct Quick hits. Discount the first Quick of each activation by 0.5 AP. A miss consumes it, a refusal preserves it and Delay resumes the same activation.
- **Sentinel** takes four direct Guard hits. One Guard payment allows two reactions before the next activation. Each consumes one charge even on a miss. Each qualifying step can trigger at most one reaction per watcher.
- **Medic** takes three successful stabilisations. The rescue immediately wakes a patient at 1 HP when they have a tile to themselves. The wound still requires recovery.
- **Usher** takes six civilians reaching an exit after the agent personally ordered them out. Independent departures and issuing an order alone give no credit. A valid adjacent order for 1 AP also directs eligible civilians within two cells of the agent, including diagonals, on the same level and visible before turning. Press and people already evacuating are excluded.

The [deed thresholds](../../crates/sim/src/soldiers/knacks.rs) double as the earned state. Headquarters shows progress and closed slots. Debrief lists new counts and unlocks. Tactical previews reflect the actual effects.

## Phase 4B.1. Spotter

Six spotting assists unlock Spotter. This separates reconnaissance from Sentinel's Guard practice. Record the first standing agent who sees each enemy, including deployment. Prefer the acting observer when several see it at once, then the lowest unit ID. Use facing, range and unobstructed sight. A teammate dealing damage through a melee or ranged hit, including a reaction or stray, by the end of the following round earns the observer one assist per enemy. The observer's own hits, environmental damage and repeated discoveries give no credit.

A trained Spotter automatically marks each new contact. Other agents add ten percentage points to the chance of a legal shot or reaction against that contact before the usual clamp. No mark grants sight. While the squad sees the enemy, update its observed cell. When sight breaks, leave the marker there. Expire it on the scout's first activation in a later round or at the end of the following round if the scout is gone. The assist deadline is independent of the mark. The three-slot rule is unchanged.

## Phase 4C.3. Specialists

Six direct Aimed hits on standing enemies unlock **Deadeye**. Halve the Aimed cover penalty before the chance cap. Half cover costs 20 ÷ 2 = 10 points and full cover costs 40 ÷ 2 = 20. Open targets, AP and the part protecting the target stay unchanged.

Two direct Aimed hits on exposed, functioning Stoker heat organs unlock **Anatomist**. Include a lethal hit. An Anatomist can also disable an exposed organ with a direct Standard hit. Discovery still requires two observers or completed research. Quick, reactions and strays never disable an organ.

An Aimed organ hit qualifies for both milestones. Count Anatomist first because it requires a rarer encounter. With one open slot and both thresholds reached, the agent keeps Anatomist. As with the other knacks the agent must return and deploy again to use it.

## A second set of knacks (2026-12-25)

Clement, 2026-12-25: "i think we can have more than 7 knacks for sure". Add seven, each tied to something agents already do, so the roles come from equipment, terrain and capture as well as shooting. Breacher and Quiet hands come from the examples in [0029](0029-soldier-progression.md). Each one changes an existing order and adds no new button.

- **Breacher** takes three breaching charges that go off. Their charges damage only the part they are on. Nobody beside it is hurt or pushed and nothing burns. What the part releases or holds up still follows, and the noise and scrutiny stay the same.
- **Quiet hands** takes three restrained enemies. One baton blow then knocks out a single-tile enemy who sees nobody from the squad and has no lead ([0038](0038-campaign-pressure.md)), whatever their HP and armour.
- **Knifework** takes six knife hits on enemies. The knife then skips armour points without wearing them down.
- **Bouncer** takes four enemies shoved. A shove that lands then leaves the enemy prone. What resists a shove still resists it.
- **Steady** takes five direct hits while kneeling, Guard included. Kneeling and standing then cost no AP ([0052](0052-kneeling.md)).
- **Bearer** takes three people carried to an exit. The agent can then use a sidearm, knife or baton with someone over their shoulder. The main weapon and other orders that need both hands stay refused.
- **Breakfall** takes going prone or down three times. The agent then lands as if from one storey fewer, which Clement proposed the same day. They stay up where a push or blast would leave them prone, and go prone where it would knock them down. Live water still knocks them down.

The first three stay permanent. The same day Clement suggested and agreed to one more slot for a separately earned uncanny knack, something the horror taught, with no swapping between missions. The next section builds it. The thresholds are guesses until somebody plays with them. Headquarters shows combat and fieldwork knacks on separate pages. The Morning Shift counts only the first seven, because its squad and rules are fixed.

## Veteran AP training

Agreed 2026-12-26. The tenth filed return opens training. The next three missions with a turn spending more than 4 AP raise the cap from 6 to 7. Three further missions spending at least 6 AP in one turn raise it to 8. Five further missions at the same threshold increase recovery from 4 to 5. The [training table](../design/soldiers.md#veteran-ap-training) describes the feedback.

Count only the agent’s payments on their own turn, at quarter-point precision. A delay suspends that turn. A fresh turn resets its spending. A gain cannot cancel earlier spending. Penalised AP, another agent’s turn and refused orders give no credit. Record one qualifying return at most per mission, even after a loss. The soldier keeps the same AP budget until the next deployment. Training doctrine cannot double a mission.

Campaign journal v72 replays this progress from the filed orders. Retain fixed AP on earlier attempts, including a v71 attempt resumed after upgrading. Tactical recording v57 includes nonzero counts by deployed Veteran ID. Hash the deployment count, current turn spending and pending credit for attempts under these rules. Preserve the previous encoding for older dispatches.

## Streetcraft and the uncanny slot (2026-12-25)

Clement sent a shortlist of eight and agreed to build it after the second set. Unlike the first fourteen, six of these are orders of their own. They appear in the context menu only for agents who have earned them.

- **Guardian** takes three colleagues stabilised or picked up where an enemy on their feet can see either of them. The agent can then change places with an adjacent colleague for 1 AP. The colleague keeps their turn.
- **After You** takes three steps of the mission's task, each finished in a turn the agent delayed. They can then delay to act straight after any unit still waiting.
- **Scrambler** takes five deliberate drops. The agent can then climb onto an adjacent floor one level up for 2 AP if the space above them is open.
- **Judo** takes three enemies shoved into something that hurts them or off a level. The agent can then shove to either side or diagonally ahead. Clement's version counted any shove, which would have earned Bouncer with the same habit, so he agreed to this one.
- **Load Bearer** takes three collapses seen. Aiming at a support already previews its collapse for everyone, so Clement agreed to a different effect: supports in view are marked without aiming, and a floor's only support looks different from a shared one.
- **Discretion** takes three missions won against a horror with no witnesses. The agent can then send a civilian out of the enemy's sight for 1 AP. A mission with no horror is not counted, because it could make no witnesses.
- **Press Liaison** takes three wins in which the agent ends a turn beside a reporter, the whole crew stays unharmed and the agent returns. End Turn and Guard count. Repeated contact on one case counts once. Dispatches begun through journal v71 or recording v56 retain the old team-wide rule. The agent can then ask an adjacent crew to follow them through the next civilian phase for 1 AP. Witnessing and scrutiny are unchanged.
- **Borrowed Eyes** takes three missions in which a turned Window watched the agent. While one is watching, the squad sees where every enemy stands. It gives positions, never sight, and [nothing explains it](0051-unexplained-horror.md).

Borrowed Eyes is uncanny. It fills a fourth slot of its own and never takes one of the three. The slot holds one knack for good, so a second uncanny knack would compete with it. The AP prices and thresholds are guesses.

## Ordinary deployments (2026-12-21)

Start the prototype with four agents and keep six funded places. Allow up to six on an ordinary case. Review opens automatically above four ready agents or for a personal rescue. Keep the original four positions. Place S5 and S6 one cell north of S1 and S2, facing into the site like S3 and S4, with base initiative 5 and 4. Those positions are the starting point for the spacing below. Service IDs follow the people when seats change. The [matched trial](../design/playtests/campaign-results.md#four-five-or-six-agents) found that extra turns can add work, so allow smaller teams. [ADR 0039](0039-founding-squad-and-recovery.md) covers the future opening and larger cases.

**Starting formation (2026-12-24).** Clement asked for the fastest people at the front, the slowest behind and less of a clump. Speed is initiative, including Reflex, because everyone walks the same distance on the same AP. The squad starts in pairs facing into the site, in turn order from front to back, with at least one empty tile between everyone where the entrance has room. Nobody starts on an exit, in a hazard, on an objective or where an enemy already looks. If the map has one agent watching the entrance, that falls to whoever is last. A cramped lobby can put two or three people side by side. The Morning Shift, standalone trials and missions recorded before this rule keep the packed block.

Campaign journal v15 and tactical recording v17 support six. Earlier journals take at most the first four ready agents for staffed dispatches. Earlier tactical recordings retain their four-agent limit. Keep existing attempts intact on restart and offer six on the next fresh dispatch.

## Prototype values

The following values live in [soldiers.rs](../../crates/sim/src/soldiers.rs) except starting HP in [prototype_map.rs](../../crates/sim/src/prototype_map.rs).

| Constant | Value | Meaning |
| --- | ---: | --- |
| STARTING_AGENTS | 4 | Prototype starters |
| FIELD_SIZE | 6 | Ordinary deployment limit |
| LEGACY_FIELD_SIZE | 4 | Limit when replaying earlier deployments |
| ROSTER_LIMIT | 6 | Hiring limit including recovering agents |
| RECRUIT_COST | 40 | Funding per hire |
| BLEED_OUT_TURNS | 3 | Own skipped turns before death |
| STABILISE_AP | 2 | Cost paid by the rescuer |
| WAKE_TURNS | 3 | Own skipped turns after rescue |
| WAKE_HP | 1 | HP on waking |
| RECOVERY_DAYS | 2 | Full city days missed after returning wounded |
| AIM_HITS_PER_POINT | 2 | Hits for one percentage point |
| AIM_PER_MISSION | 4 | Maximum gain per sortie |
| AIM_CAP | 30 | Maximum aim bonus |
| PROFICIENCY_PER_MISSION | 2 | Maximum percentage points gained per mode in one mission |
| PROFICIENCY_CAP | 10 | Maximum percentage points per mode over an agent's career |
| TOUGHNESS_CAP | 10 | Extra HP at one per survival, for 10 + 10 = 20 HP |

## Completing the catalogue (2026-12-25)

Add the remaining 21 ordinary, seven uncanny and five shared abilities from the [catalogue](../design/knacks.md). Start with three ordinary slots and one uncanny slot. The Morning Shift keeps the original seven. Use the same symbols at headquarters, in debrief and on applicable tactical orders. Check orders in the simulation before presenting them. An impression may draw a symbol in fog but cannot grant sight.

The [pair abilities](../design/knacks.md#shared-knacks) belong to two service IDs. File their deeds only when both return. Count mutual aid once in each direction. Deploying together enables the earned abilities, without reserving personal slots or adding a preparation step. A restart discards unfiled deeds.

For the first playtest, Catfoot removes the cost of crossing doors and rubble since neither makes noise. Keep Bouncer and Follow-through separate. Bearer covers both types of rescue, Fireman’s Lift counts agents and Relay counts civilians. Cold Reader respects the autopsy prerequisite. Use an adjacent encounter for Bad Feeling and a witness site for Déjà Vu until exposure and Afterimages have rules. These substitutions, costs and milestones are provisional.

## Discovering rarer deeds

Show each deed and threshold on demand in the HQ catalogue, including at zero. In the 200 campaign trial, Cold Reader, Matador and Undertow were never earned. Keep three credits and the original deeds. Add a personal sighting of a turned Window for Cold Reader, a horror missing the agent in melee for Matador, and seeing a Silt crawl on dry land for Undertow. A sighting only counts as that Knack’s first credit of the case. This prevents repeated views or a witnessed transformation and the resulting sighting from paying twice. Keep the original effects, autopsy requirement and limits.

Journal v75 and recording v60 distinguish these dispatches by their growth rules and state hash. Keep the original deeds for historical attempts across reload, resave and restart. A fresh deployment uses the expanded rules.

## Replay and scope

Campaign journal v6 records whether each staffed attempt tracks proficiency. Replaying the decisions rebuilds the roster. Tactical recording v7 stores the starting Quick, Aimed and Guard values with each agent. The state hash covers the starting bonuses, pending mode credit, identity, growth, general hit credit, wounds and countdowns. Staffed v5 campaign attempts and v6 tactical recordings keep their original hashes and growth rules. New dispatches after an upgrade earn proficiency. A restart repeats the original deployment.

Campaign journal v8 records whether each attempt tracks knacks. Tactical recording v9 stores the four starting counts in Quickdraw, Sentinel, Medic and Usher order. The hash covers starting and pending counts, evacuation orders awaiting exits, Quickdraw use and remaining reactions. Earlier staffed attempts preserve their original progression on reload and restart. Fresh dispatches enable knacks.

Journal v9 records whether a dispatch tracks spotting. Recording v10 appends an optional assist count after the original four counts. Hash the first observer, discovery round, credit and remembered cell. Older attempts keep their original growth model and encoding through restart.

Journal v11 records whether the dispatch tracks specialists. Tactical recording v12 appends the pair of Deadeye and Anatomist counts after Spotter. Include both starting and pending counts in the new hash. Older attempts retain their previous growth rules and encoding, including campaign Stokers from journal v10.

Journal v52 records whether a dispatch counts the second set of knacks. Recording v45 stores those seven counts for each agent in squad order. Add starting and pending counts to the hash under a new tag, and a mark on a Breacher's charge. Older attempts keep the first seven, their hashes and their rules through restart.

Journal v56 and recording v47 do the same for the eight streetcraft knacks, under another tag. The civilian who shelters and the agent a news crew follows are part of the hash only while they do so.

Journal v72 and recording v57 introduce personal press contact and a second uncanny slot for Veterans. Hash the contact flag and capacity on new deployments. The casebook counts returns even on failed cases. Filing the tenth opens a slot for the next deployment, retaining any partial counts. Old attempts still use one slot and team-wide press credit through restart. Standalone recordings carry the IDs of deployed Veterans. From day 15 a generated applicant brings one of their three ordinary knacks from [prior work](0048-bureau-personnel.md).

Journal v63 records whether a dispatch tracks the new catalogue. Recording v51 stores 28 additional counts per agent and five flags per possible pair of seats. Include the new orders, pending deeds and temporary effects in deterministic replay. Preserve earlier attempts on reload and restart, including their original hashes.

Journal v71 records whether a dispatch counts towards Reflex. Recording v56 stores each agent's credit towards the next point. Earlier attempts keep the Reflex their agents started with.

Journal v15 records new hires as appointments with a service ID and the source of funding. Replay earlier Recruit and SenateAid decisions with zero tactical bonuses even after upgrading. Tactical recording v17 appends Reflex. Earlier recordings default to zero. Rebuild opening order after deployment and grant the normal opening AP to the first actor only. See [0048](0048-bureau-personnel.md) for personnel files.

Compatible pre-roster attempts keep anonymous units and do not grant retroactive growth or losses. A successful load upgrades the journal on save. Standalone section previews still use anonymous squads. [ADR 0028](0028-rules-consistency-fixes.md#implementation-status) records civilian HP and first aid. Captives and non-lethal actions are built under [ADR 0027](0027-unconscious-bleeding-out-and-captives.md). Professional courses remain a separate proposal.
