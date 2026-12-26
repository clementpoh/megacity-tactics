# Daymark: The Slumbering City

*Working title*

A squad-based tactical game in the spirit of X-COM: Apocalypse, built in Rust with Bevy.

You direct the Bureau of Civic Assurance in **Daymark**, a domed city that makes its own daylight. Your teams use the codename **VIGIL**. To confront the horror spreading through the city, you depend on the rival factions that run it. Where you fight, what you break and who sees it all shape those alliances.

**New here? Read the [one-page introduction](docs/design/introduction.md).** It covers the city and how a campaign plays, without spoilers. This README and the pages below describe creatures and story events.

## Docs

- [Design guide](docs/design/README.md) · [Playable campaign](docs/design/campaign.md) · [Controls](docs/design/interface/controls.md#key-map)
- [Decision records by topic](docs/decisions/README.md) · [Rules and tests](docs/design/implemented.md) · [Open questions](docs/design/open-questions.md)
- [Working in this repository](AGENTS.md)

## Running

Requires Rust 1.97.1 or newer (Bevy 0.20's minimum). On Linux, Bevy also needs system libraries such as Wayland, ALSA and udev development packages; see Bevy's Linux dependency guide.

```sh
cargo run
cargo test
```

Choose **New Campaign** to meet the founders at the tram stop in *The Morning Shift*. Use the mouse or the arrow keys and **Enter**. **Esc** goes back. **Settings** controls sound, title animation and fullscreen for this session. [Saving and resuming](#saving-and-resuming) explains when the opening saves and how to continue at headquarters.

The game saves each tactical mission attempt to `playtests/` in the working
directory. Starting or restarting a mission opens a new file. Replay an attempt
headlessly with the same build to print its final simulation hash.

```sh
cargo run -- --replay playtests/<recording>.jsonl
```

## Playtests

Try [The Glasshouse files](docs/design/playtests/disclosure.md) under **Developer Playtests → Next page → Selective disclosure**. File three reports and see who gets the evidence.

Choose **Developer Playtests** on the title screen to practise without opening a campaign. The list includes The Morning Shift, Orchard Row, Two Taps, Below — The Third Shift, The Early Ward, creature encounters and city sections. Use **Next page** to browse and **Esc** to go back. **Esc** at the tram stop leaves the standalone Morning Shift.

Choose **Political missions** for the checkpoints below. From a running campaign’s city map, click **Playtests** or press **Enter** to open the same list. Click a row or press its displayed key.

| Mission | Full start | Jump to a decision (default keys) |
| --- | --- | --- |
| [East Ward](docs/design/playtests/east-ward.md) | **1** | **2** return the sealed register, **3** send a copy, **4** file after the leak |
| [The Last Tram](docs/design/playtests/last-tram.md) | **5** | **6** leave with three safe or stay for Mira |
| [The Dry Ledger](docs/design/playtests/dry-ledger.md) | **7** | **8** send or withhold the shift list, **9** file after withholding |

A checkpoint stops **before** the choice. Right-click the active agent to see the order, or press **Enter** twice. To decline, walk away or end the turn. At the report use **1**, **2** or **3** to compare the consequences across attempts.

**Esc** then **Enter** ends the attempt and returns to Playtests. Pick the same row to try the other choice. **Restart mission** starts from deployment. **Esc** from the list returns to the screen that opened it. The campaign stays paused, including when you file. Each run records the complete attempt, including the commands that reached the checkpoint. The checkpoints ship inside the game.

## City view

Click a district label to see its incident and deadline. **Deploy** or **1–4**
sends the squad to the open case in the Hub, Reservoir, Terrace or Market.
**Wait a day** or **Space** advances all deadlines. **Heat guide** explains press
coverage, funding cuts and inquiries. A host at
+6 or above requests help on new calls. At −6 or below you enter uninvited.

### Filing a report

After a mission, click a filing option or use its key. The preview shows the
price, victory payment, added heat and projected funds, heat, secrecy and spread after the day passes.

| Key | Filing | Price | Extra heat |
| --- | --- | --- | --- |
| **Enter** or **1** | Suppress | Full witness and injury bill | 0 |
| **2** | Selective disclosure | Half, rounded up | 1 |
| **3** | Publish | Free | 3 |

With witness testimony, **2** opens [three recipient previews](docs/design/campaign.md#who-gets-the-testimony). Press **1** for a named Pax referral, **2** for an anonymous Panorama story or **3** for a sealed Senate brief. **Esc** returns without filing. Your choice helps on the next mission. With injuries alone, **2** files immediately.

Without witnesses or injuries, **Enter** files the report without a disclosure
charge. All choices pay compensation to each outside owner suffering at least
100 damage, at 10% rounded down. The host reacts through standing instead.
See [the complete rules and worked examples](docs/decisions/0035-mission-consequences.md).

### City controls

| City control | What it opens |
| --- | --- |
| Click a building | Its dossier, owner, accessible areas and latest case |
| **Dossier** or **I** | The selected district's incident file. The button also opens the directory in quiet districts. |
| **M** | Correspondence from the latest campaign update. **Open file** follows a case to its property. |
| **L** | Tour of the [nine faction headquarters](docs/design/factions.md#headquarters), including Skyward on the Rim and Caisson underground. **File** opens the property. |
| **B** | Headquarters. Hire an agent for 40 funding or pay for one restoration at a time. Waiting or completing a mission advances construction. **Enter** opens the [room tour](docs/design/campaign.md#headquarters). Use **←** and **→** to browse and **Esc** to return to the ledger. |
| **←** and **→** | Browse buildings in the same district, letters or landmarks |
| **Esc** | Return to the map |

Use the **Ring** button in a dossier to jump to the next populated boulevard
in that district. **Civic** wraps back to the landmarks. Browsing leaves the
clock alone. Only an active incident permits deployment.
The address stays fixed through a restart and is recorded in each new replay.
After one day, an outside faction can send a team to an open case. Check
**Mail** and the dossier for who arrived and how their relations with the host
changed. Their personnel will be in the section if you deploy.

### What changes after a mission

Two calls start open. One new case can open each day, with a second on even-numbered days if a district is free. Each lasts two days. **Due today** marks the last chance to respond. With two deadlines today, taking one leaves the other to its owner.

The Senate pays 10 per day. A win pays 20 when starting secrecy is above 40 and 10 otherwise. Crossing 40 at debrief affects the next win. At debrief, compare projected funds, heat, secrecy and spread. With witnesses, **Suppress** preserves secrecy, **Selective** costs 3 secrecy and **Publish** costs 9. Secrecy starts at 100. The press arrives earlier at 70, panic spreads farther at 40, and hearings reduce payments for suppression at 20. At zero the news is public and you keep playing.

A missed case adds 5 spread in that district and defeat adds 10. Win an investigation to remove 5 or containment to remove 10. Look for extra Windows at 10, flooding and Silt at 20, and more containment calls at 30. Heat fades over time. Spread persists. Enemies now investigate sounds and remember places for three rounds. Breaking sight still protects you from an unseen attack unless a Window shares your position. See [the rules and tuning values](docs/decisions/0038-campaign-pressure.md).

### Agents and rescue

Open **B** to see the six roster places, who deploys and when wounded agents return. The ordinary campaign starts with four agents. Hire two for 2 × 40 = 80 funding to deploy six immediately. The game suggests up to six ready agents in joining order. Review opens automatically with more than four ready or when a contact needs help. **Dossier → Choose squad** also opens review on an ordinary case. Use the numbered controls to remove or add agents, **Enter** to deploy and **Esc** to cancel. On a mission, **click a bleeding ally next to the active agent** to stabilise them for 2 AP. Three of their own skipped turns exhaust the rescue window. A stable agent wakes after three more skipped turns with 1 HP. Carry a downed colleague out or recover the field once it is clear. Living agents left on contested ground go missing. Rescued agents miss two days. Confirmed deaths are permanent. With nobody left and less than 40 funding, **B** offers a Senate recruit for −3 standing and the next victory payment. You can also wait for the grant.

Choose **File** beside an agent or applicant to read their background and see all five attributes before hiring. **Left** from the roster opens the applicant when available. Use the arrows to browse files and **Esc** to return to the roster. Aim, Toughness and Reflex affect missions. Strength and Resolve are displayed for future use. Every agent can carry a colleague today.

Each new campaign has its own cases, applicants and personal connections. To follow the first personal rescue below, start from the documented campaign in a separate slot. Use a fresh destination if this one already exists.

```sh
mkdir -p saves
cp -n crates/game/tests/fixtures/first-campaign.json saves/first-campaign.json
cargo run -- --campaign saves/first-campaign.json
```

In that campaign, hire Rin on day one, wait one day and open Market ward with **4**. Rin is already selected. Press **Enter** to send all five, or press **4** again to leave Sol behind before confirming. Have Mara direct Elias Tan (C20) to an exit. Once he gets out, extract the team or recover the field, then debrief and open **B → File → Service record** beside Rin. Both files record what Mara did. If a later rescue concerns someone Mara knows, Rin can volunteer in squad review. You still choose who goes.

Stabilising a colleague also appears in both files. After a permanent loss, open **B → Memorial** and choose a file to read the agent's service record. [How personal cases work](docs/design/personnel.md#a-call-from-the-tunnels).

Choose what each agent carries with **E** in squad review or on their file at headquarters: a main weapon, a knife, baton or sidearm, armour, a helmet, a backpack and two belt items. Right-click gear on the floor to take it. What nobody brings home is lost. See [the items](docs/design/equipment.md#what-you-can-play).

Returning agents improve through practice. Direct hits on enemies with **Quick**, **Aimed** or **Guard** add one percentage point to that mode at debrief, up to two per mission and ten in total per mode. Check each agent's bonuses at headquarters with **B**. The [soldier rules](docs/design/soldiers.md) explain how these bonuses combine with general Aim and how Toughness grows.

To [compare five campaign strategies](docs/design/playtests/campaign-balance.md) without opening a window or touching your save, run the following command for 100 seeds and 25 days starting at seed 1.

```sh
cargo run --release -p sim --example campaign_balance -- 100 25 1 current > balance.csv 2> stalls.log
```

Open **B → Daybook** to read the Bureau's pages on creatures, hazards, gear, factions and the city. The carbine and the hazards are there from day one. A creature's card appears once an agent has seen one, and fills in with defeats and finished studies. See [the Catalogue](docs/design/interface/catalogue.md).

Open **B → Knacks** to check each agent's progress. Use **Right** and **Left** to switch between Knacks and the roster. Press **Right** again for the fieldwork page. Look for the same icons in action previews to see which abilities apply. The first three milestones each agent reaches become permanent at debrief. Their effects apply automatically from the next mission. See the [knack catalogue](docs/design/knacks.md) for the details.

A few of them:

| Knack | Earn it with | Effect |
| --- | --- | --- |
| Quickdraw | 6 direct Quick hits | Save 0.5 AP on the first Quick of each activation |
| Sentinel | 4 direct Guard hits | React to two separate steps with one Guard order |
| Medic | 3 stabilisations | Revive the patient immediately at 1 HP |
| Usher | 6 people reaching exits on that agent's orders | Direct nearby visible civilians with the same evacuation order |
| Spotter | 6 first sightings followed by a teammate damaging that enemy | Mark new contacts for allies and remember the last observed cell |
| Deadeye | 6 direct Aimed hits | Halve the Aimed cover penalty from 20 to 10 or 40 to 20 percentage points. |
| Anatomist | 2 direct Aimed hits on exposed, working Stoker heat organs | Standard hits can also disable an exposed organ. |
| Steady | 5 hits while kneeling | Kneel and stand for free |
| Knifework | 6 knife hits | The knife ignores armour |
| Bearer | 3 people carried to an exit | Use a sidearm, knife or baton while carrying someone |
| Breacher | 3 breaching charges set off | Charges break only the part they are on |
| Quiet hands | 3 enemies restrained | One baton hit knocks out an enemy who has not noticed the squad |
| Bouncer | 4 enemies shoved | A shove also leaves the enemy prone |
| Breakfall | 3 times knocked over or down | Land as if from one storey fewer, and keep their feet when pushed |

### Vatborn escape

From day 4, watch Terrace ward for **Vatborn escape** at House Amarant. Clear the Isolation Wing and secure the site. Choose **1** to return the body for 15 funds and +3 standing or **2** to keep it for research at −13 standing. Both adjustments apply on top of normal mission rewards and losses. Use **Esc** to change custody before filing.

If you keep the body, restore Quarters and the Laboratory. Select **Study Vatborn tissue** at HQ. **Field evidence** keeps the study, earned cards and any related open case together. The [U3 report](docs/design/research.md#vatborn-tissue) arrives after one campaign day.

For a quick playtest, copy the day 5 save with the Laboratory open. Launch **Terrace ward** with **3**. Make a new copy to try the other decision.

```sh
mkdir -p saves
slot=$(mktemp saves/vatborn-XXXXXX)
cp crates/game/tests/fixtures/vatborn-escape.json "$slot"
cargo run -- --campaign "$slot"
```

### Bulwark breach

From day 10, watch Terrace ward for **Bulwark breach** at the Glasshouse packing bay. The earlier Vatborn call must have ended. Any outcome counts, including an expired call. A completed U3 study gives the squad a field briefing before deployment.

Try the day 10 save with no research. Press **3** to review the case and **Enter** to deploy. The standalone study is still available through `cargo run -- --section bulwark`.

```sh
mkdir -p saves
slot=$(mktemp saves/bulwark-XXXXXX)
cp crates/game/tests/fixtures/bulwark-breach.json "$slot"
cargo run -- --campaign "$slot"
```

### Research that leads to gear

Open **B → Research** on day one. Order **Lean composites**, click **Wait a day** twice, then open an agent's file and press **E** to issue a composite vest. Restore the Workshop to copy the rifle and plate, and the Laboratory to study creatures. Win a mission after bringing down a Window, Silt or Bulwark to open its study. [What each project gives](docs/design/research.md#what-you-can-research)

### Stoker research

Look for **Stoker** on a district card. Win the Combat or Investigation case to recover tissue. An investigation only requires the two evidence sites. Restore Quarters and the Laboratory, then open **B → Study heat organ**. The order costs 10 funds, adds 1 lab exposure and raises spread in the sample’s district by up to 5. After one day, every team identifies the organ on sight. [Research rules](docs/design/research.md#heat-organ-study)

For a short playtest, copy the recorded investigation into a separate slot. Use a fresh destination if this one already exists.

```sh
mkdir -p saves
cp -n crates/game/tests/fixtures/stoker-lab.json saves/stoker-lab.json
cargo run -- --campaign saves/stoker-lab.json
```

On day 26, open **B**, commission the study, click **Wait a day**, then **City map**. Press **2** for Reservoir ward. To compare, play a second copy and skip the order.

### Saving and resuming

**New Campaign** creates a separate journal such as `saves/daymark-001.json` in the working directory. Each new campaign has its own seed. Reloading or restarting a mission retains it. The game saves decisions and the active mission automatically. **Continue** opens the most recently modified campaign. **Load Campaign** lists campaign journals in `saves/`, including older `campaign.json` saves. Both options are disabled until the game finds a journal. Select **Next page** to browse longer lists.

To skip the menu and start on the city map with four agents, use a fresh filename. An existing path resumes that campaign instead.

```sh
cargo run -- --campaign saves/second.json
```

To start [The Morning Shift as a campaign](docs/design/opening-chapter.md#play-the-connected-campaign), pick a fresh filename. Repeat the command to continue.

```sh
cargo run -- --opening saves/morning.json
```

The investigation restarts at the platform if you quit before **Take command**. After that the game saves the search and subsequent campaign. File the first report to reach HQ on day one. Check the missing-person record, then press **Esc** and **4** to review the inspector rescue in Market ward. **Enter** confirms the squad. You can answer another call instead. The ordinary campaign and both `--section` starts remain available.

From day four, the next free Market ward call is [Two Taps](docs/design/opening-chapter.md#two-taps). Check **B** and the **Crew file** for all five inspectors. A missed rescue leaves the manifest lead available.

After a sighting, one intervening city day passes before [Below — The Third Shift](docs/design/opening-chapter.md#below--the-third-shift) can appear in Market ward. Without a sighting, look for an emergency from day eight. Rescue P. Das and investigate the time clock at B42.

After filing B42, advance two more days if you kept the roll or three otherwise. Press **B**, then **1**, to open [The Returnees](docs/design/opening-chapter.md#the-returnees) at HQ. Restore Quarters and the Laboratory to commission **Assess exposure**. The report remains on file if you wait.

Watch Terrace ward for [The Early Ward](docs/design/opening-chapter.md#the-early-ward). Evacuate three people. Check the sealed door and decide who takes the patients into care. Once you have a baseline and at least one evacuated patient, return to **B → 1** and select **Screen patients**. An active link opens [Suppression therapy](docs/design/research.md#suppression-therapy) in the same file. After one day in care the patient can give an account. Isolation continues.

**Older saves.** Campaign journals from version 2 onward still load, and upgrade on the first autosave after validation. Version 1 slots need the build that wrote them. The current versions are the `VERSION` constants in [versions.rs](crates/game/src/saves/versions.rs) and [playtest.rs](crates/game/src/playtest.rs). What already happened keeps the rules it was played under: past filings, earlier days and any mission in progress replay unchanged, including after a restart. New missions use the new rules. Journals before version 19 keep the original fixed seed.

Version 9 East Ward and version 10 trial recordings still resume. Use the same game build when resuming. A broken file, an unsupported version or a mission hash mismatch stops loading before the game writes to that slot. Use one running game per save file.

The [miniature](crates/game/src/city/skyline.rs) shares its address book with
[the simulation](crates/sim/src/sites.rs). The district labels mark wards and
camera trips target the actual property. Trains, pedestrians, taxis, airships,
fountains and Panorama's displays move independently of the campaign clock.
[City materials](crates/game/src/city/texture.rs) generate repeating colour
and normal maps at startup. The buildings share one material per finish.
Each finish sets its texture scale in miniature coordinates, and smaller
mip levels filter the detail as the camera pulls away.

[Mission layouts](crates/sim/src/venues.rs) cover 24 faction headquarters areas,
the shared Hub plaza, Pump Street in Market hall and 453 numbered properties.
The numbered addresses use residential, factory, hospital and shop templates
with individual entrances and service bays. Each area has two playable sections,
so 479 areas give 958 small maps. A mission spans [one to five floors](docs/decisions/0032-map-generation.md#playable-floors).
The Senate’s delegates’ aisle occupies floors 67–70.

## Try a section directly

Run `cargo run -- --section amarant` for a three-floor investigation. These
standalone cases record tactical replays and leave campaign saves alone.
To retry, press **Esc**, choose **Restart mission** and confirm. Close the window to leave a standalone session.

| `--section` | Location | Assignment |
| --- | --- | --- |
| `dry-ledger` | Caisson maintenance tunnels | Visit two sites and decide whether to send the shift list or file quietly |
| `last-tram` | South arcade | Evacuate three people, find Mira and beat the press to earn both rewards |
| `stoker` | Field study | Discover the heat organ and defeat the Stoker |
| `stoker-large` | Large field study | Watch a 2×2 Stoker break through a narrow opening |
| `bulwark` | Amarant field study | Compare the plated front and exposed flank of a 2×2 war-graft |
| `vatborn` | Amarant field study | Face a one-tile brute with a heavy forearm |
| `borer` | Field study | Hear a Borer dig and knock it off its feet |
| `husk` | Field study | Bring down a Husk and deal with the shell that gets up |
| `murmuration` | Field study | Bring down a flock that flies over walls |
| `office` | The Bureau's own office | [Defend it against a raid](docs/design/headquarters-raid.md) |
| `east-ward` | East Ward hospital | Rescue the nurse and decide who gets the patient register |
| `senate` | Delegates’ aisle and private box | Evacuate three people |
| `amarant` | Seedling walk and overhead path | Visit both evidence markers |
| `caisson` | Underground lift junction and gantry | Escort the marked worker to safety |
| `residence` | Apartments and shared landing | Visit the terminal and return to the west exit |
| `market` | Single-storey Pump Street delivery lane | Hold the seal through two round ends |
| `pax` | Amarant Glasshouse | [Evacuate three people while Pax prioritises a Silver occupant and Amarant assists staff](docs/design/policing.md) |
| `excavation` | Caisson shaft from B42 to B38 | Collect evidence at the bottom and top |
| `morning-shift` | Interview the supervisor and check the log, then search Orchard Row | Find the source of the disturbance, evacuate three and bring the team home |
| `early-ward` | Amarant hospital at 06:42 | Evacuate three, check the door log and decide custody |
| `third-shift` | Caisson excavation at B42 with the changed worker free | Rescue P. Das and try to secure the master roll |
| `two-taps` | Caisson service concourse with a replacement squad | Evacuate three passengers and investigate the lift |
| `orchard` | Orchard Row tram platform and irrigation gallery | Get three bystanders to safety |

Run `cargo run -- --section third-shift` for the pursuit without advance leads. Press **O** to cycle markers. Step on blue to locate Das and red to secure the original before round seven ends. The blue desk still works if the worker takes the roll. Evacuate Das and get your squad to safety.

Run `cargo run -- --section two-taps` to try the encounter on its own. Press **O** to cycle markers. Step on the gold bay, then right-click your active agent for **Follow signal**. Copy the ledger at the blue archive. Reach the red lift and use **Hold lift** when the worker arrives. Green markers are exits.

Run `cargo run -- --section morning-shift` for [The Morning Shift](docs/design/opening-chapter.md#playable-investigation).
Click a numbered marker or choose **1** or **2**. **Enter** takes the first
option. **Esc** restarts the investigation. At the lift, **2** replays the
recording. After the empty car arrives, choose **Take command** to lead the
four founders. **O** points to the stairs, then the flooded room. Use **X**
on a stair to change floors. Move beside the duty radio for an optional lead.
The first sighting switches **O** to the exits. **Y** returns to the active
agent. Move alongside bystanders and click to send them to safety. Anyone
already safe counts toward the three needed. You can stay to help others.
Use the active agent’s menu at an exit to leave, or recover the field once clear.
Restarting the search returns
to the checkpoint at its start. Neither Orchard Row section changes your campaign save.

Run `cargo run -- --section orchard` to go straight to the [evacuation](docs/design/opening-chapter.md#playable-orchard-row-study).
The squad starts by the tram. Move alongside a bystander and click them to
order an evacuation. **O** cycles through the three exits. Hover over the log
beside the lift or the radio downstairs for clues. Use **F** over the lift
when adjacent, or **X** while standing on the lift or a stair. **Enter** opens
the keyboard cursor and tile actions. The steam below the queue clears after
two rounds. The console next to the water releases more.

Run `cargo run -- --section bulwark`. Press **Space** to switch from Mara at the plated front to Ivo at the exposed flank. Press **Tab** with each agent to compare previews. The front plate stops melee and ranged hits, including Guard and strays. An exposed flank takes normal damage. To try the water route from a fresh start, hold **Shift** and click the blue tank, then the orange conduit. The preview shows the affected cells and the 50 collateral charged to House Amarant if the graft dies.

Silt can follow you onto land. A dry step costs double. The first turn a Silt ends on land leaves it drying. If it ends the next turn dry too, it dies. Reaching water resets the count.

Run `cargo run -- --section vatborn`. Press **Space** twice to pass both agents’ turns and watch the Vatborn close the gap. Its Heavy Punch sends the first agent one tile back. They land prone and spend 1 AP to stand. A wall collision instead costs a turn. Both agents can hit it from the front. Losing the graft costs House Amarant 25 collateral in the standalone report.

For the Haymaker, start the same study and move the first agent one tile directly away from the Vatborn before passing both turns. The brute closes the gap and raises its fist. Step off the red X to dodge, or pass both turns again to see a two-tile throw.

Run `cargo run -- --section stoker-large` to try the larger body without changing a campaign. Press **Space** twice to pass both agents’ turns. The Stoker breaks through the wall and comes into view of both agents, revealing its heat organ. The coral outline shows all four occupied cells. Click a visible part or press **Tab** to select the creature. New campaign Stoker cases use this size when there is room on the patrol deck.

Run `cargo run -- --section stoker` to try Spotter and creature anatomy together. Mara starts with Spotter and marks the Stoker for Ivo. With default controls, press **Space** to end Mara's turn, **Q** to turn Ivo left, then **3** for Aimed. Press **Tab** to select the Stoker, inspect the preview, then press **Enter** to confirm. You can also click the Stoker and choose **Confirm Aimed**. A direct hit shuts down healing and steam for the encounter. The mark gives Ivo +10 percentage points before the 95% limit. Orange corners show a visible mark and blue corners show its last observed cell.

In [The Dry Ledger](docs/design/playtests/dry-ledger.md), press **O** to locate the evidence and the blue shift desk. Right-click the agent at the desk to send the list for 1 AP. Caisson rewards sending it even if you withdraw. For the Senate, win without sending and file quietly. Resume with `cargo run -- --resume-ledger playtests/<recording>.jsonl`.

In [The Last Tram](docs/design/playtests/last-tram.md), press **O** to locate Mira and the exits. Caisson rewards getting Mira out. The Senate rewards getting three people out before the press arrives. You can stay after the third departure. Right-click the active agent on a mint exit to leave individually. Resume with `cargo run -- --resume-tram playtests/<recording>.jsonl`.

In [East Ward](docs/design/playtests/east-ward.md), **O** cycles the markers. Stand on a marker and right-click your agent to act. Collect, return or transmit for 1 AP each. The nurse reaching safety lets you stay or go. Leave individually at mint exits for free, then file with **1**, **2** or **3**. Resume with `cargo run -- --resume-ward playtests/<recording>.jsonl`.

The [room kits](docs/decisions/0032-map-generation.md) cover apartments,
shops, the Market delivery lane, hospitals, factories, administrative offices,
control halls and substations. Each section draws four rooms or stalls. Changing the incident leaves the structure in place.
Run `cargo test -p megacity-tactics --test section_runs -- --nocapture` to
compare an idle squad with scripted play against normal enemy turns. The
script knows the map and checks each recording against its final state.

For a visual check, run
`cargo run --example calyx_landmarks_check -- /tmp/calyx-sections 1440 810 sections`.
Each set of three PNGs shows the opening with normal fog, an overview of
all decks and a rotated entry-floor view. The last two reveal terrain
for inspection. The standalone missions use normal visibility throughout.
Replace the final `sections` with `areas` to capture a front section of each
of the 30 area types. The log pairs the area index with its address. For
index 7 the opening, cutaway and lower floor are `0070.png`, `0071.png` and
`0072.png`. Use `audit` for the [same 30 locations without the HUD](docs/design/playtests/entrances.md).
Use `cutaways` to compare the seven opening views with a reverse
angle and the same angle after pressing **Page Up**. Fog stays on in all three.
Use `floors` for a revealed view of every floor in both wings of each area
type. The last digit is the local level, counting up from zero. For example,
`0460.png` through `0464.png` show the five decks of the excavation.

For a [matched art review](docs/design/art-direction.md#matched-reviews) run
`scripts/review-art.sh glasshouse` or `scripts/review-art.sh market`.
Use `scripts/review-art.sh atlas` for all tactical area types or
`scripts/review-art.sh city` for the strategic map and its landmark tour.
Open the reported HTML file to compare pictures, frame intervals and memory.
Pass `--baseline <previous-run-directory>` to compare a new pass.

For a [Glasshouse before and after comparison](docs/design/fittings.md#glasshouse-visual-study),
run `cargo run --example calyx_landmarks_check -- /tmp/seedling-before 1440 810 glasshouse`.
After the change, run it again with `/tmp/seedling-after` as the output directory.
Match the five PNGs by filename to compare the aisle at eye level, the galleries,
the overhead view and a glass case before and after damage. Use the
[location review](docs/design/art-direction.md#reviewing-a-location) to check the
result in play with `cargo run -- --section amarant`.
For a staged daylight reveal, use `glasshouse-window` in a fresh output directory.
The [Glasshouse study](docs/design/fittings.md#glasshouse-visual-study) includes the video encoding command.

For the [Senate study](docs/design/fittings.md#senate-visual-study), use `senate`
for seven fixed views, `senate-live` for the tactical cameras and `senate-vote`
for the staged roll call. Play the evacuation with `cargo run -- --section senate`.

### Raid on the office

Run `cargo run -- --section office`. Raiders come through the street door for the captive in Containment, two floors down. Press **O** to see what they are after. A raider has to end a turn beside it, and then runs for the street. Put them down and move an agent beside what they dropped to get it back. [The design page](docs/design/headquarters-raid.md) says what is built.

## Tactical view

The upper right panel gives the objective and current progress. Gold arrows mark
the points you need. **O** cycles through them and selects their floor. The squad arrives near
the north lift or platform. The brass edge marks the playable boundary.

| Mission | Success condition |
| --- | --- |
| Combat | Clear the section of enemies |
| Rescue | Get the designated staff member C20 to an exit |
| Investigation | Move onto both evidence sites, in either order |
| Containment | Keep a squad member on the seal at two consecutive round ends |
| Infiltration | Reach the terminal and bring the same agent to the marked west exit |
| Evacuation | Get three civilians out. Press do not count. |

**Civilian first aid.** Civilians start with 3 HP. At zero they collapse. Move an agent next to them and click them or choose **Stabilise** in the keyboard tile menu. It costs 2 AP. Bleeding lasts three civilian phases and fire shortens the deadline. Stable patients wake at 1 HP after three phases. Keep the route to an exit clear.

**Bring the team home.** In new campaign dispatches, The Last Tram and the search in The Morning Shift, you can keep playing after meeting the goal. Right-click the active agent or press **Enter** twice. On an exit choose **Extract agent** or **Leave the arcade**. Review the warning and confirm with **Enter**, or use **Esc** to keep playing. Use **Recover field and finish** once the section is clear. **Abandon operation** leaves anyone still inside missing. Check **B** for missing colleagues and **O** for a recovery location on a later visit to the same district.

**Carry an agent.** Open a downed colleague’s tile menu from an adjacent tile. **Carry agent** costs 1 AP. Moving and riding a lift cost twice as much. Stabilise bleeding for 2 AP even while carrying them. Extract together for free or set them down on a clear adjacent tile for 1 AP.

**Move a casualty.** Right-click a downed civilian or use **Enter** on their tile with the keyboard cursor. **Pull back** steps away and slides them onto your old tile for the step cost plus 1 AP. **Pick up** costs 1 AP and doubles movement costs. Bleeding continues. Open the carrier’s tile menu to stabilise the patient or, on an exit, **Evacuate patient** for free. To put them down for 1 AP, open an adjacent clear tile’s menu. In East Ward and The Last Tram, leaving with a patient rescues them too.

Click an adjacent civilian, diagonals included, to order evacuation. They travel in the civilian
phase. A person who gets out independently also counts. Losing the courier
fails infiltration. Losing the squad fails any objective. See
[ADR 0034](docs/decisions/0034-section-operations.md).

Hover a visible adjacent enemy to see melee odds. A frontal attack has an 80%
chance to hit. A flank has 100%. Both cost 2 AP. Select the enemy to compare melee, shove and ranged options.
Human patrols can scare bystanders through violence. Only creatures,
turned Windows included, create horror witnesses.

Hover a destination to see the route and remaining AP. Hold **Alt** over
the agent or destination to preview sight and available shots. Hover an
enemy for the hit calculation and risk to property. Green dots mean clear,
amber dots mean cover, and red dots stop at a visible obstruction. A dashed blue
line marks squad sight alone. Cover applies automatically from the
protected side. Agents beside walls brace between turns. A wall parallel
to an open lane can leave the agent exposed. Red marks show what a stray
could hit, including allies and civilians. A solid tracer shows a shot in flight.

**Select an enemy** by clicking it or pressing **Tab** to cycle through enemies
the squad can see. Compare **1 Quick**, **2 Standard** and **3 Aimed** side by
side, and **4 Sidearm** if the agent carries one. Each shows the current chance and AP cost. Hover for details or select
with a number key or the arrows. Standard is the initial choice each turn.
An unavailable action stays visible so you can inspect the reason.

**Enter** or **Confirm** commits the selected action. You can also click a
choice and click it again to confirm. The first click on a mode in a newly
opened panel only selects it, even if it was highlighted already. **Esc** or
right-click cancels. Selecting a target or changing modes costs nothing.

**Play without a mouse.** Press **Enter** on the map for a tile cursor at the
active agent. Move one tile per arrow press. Use **Page Up / Page Down** or
**comma / period** to change floors. Hold **Alt** to preview sight. Press
**Enter** on a tile to see the same actions as right-click, use the arrows
to select a row, then **Enter** to confirm. This includes movement, evacuation,
fixtures and aid. Move the cursor across a rail to select the edge. **Esc**
backs out one step. Outside the cursor and menus the arrows pan the camera.

Hover **Guard** to preview the area. Turn with **Q / E** before pressing
**G**. Guard spends 2 AP and ends the agent's turn. The first visible
enemy step in range triggers one reaction at −15 percentage points.
The gold eye disappears when the agent reacts or starts their next turn.
Unused Guard AP is lost.

Press **K** to kneel for 1 AP. The agent's own shots gain 10 percentage points,
Guard included, and shots at them from two or more tiles away lose 15. Melee
always hits someone kneeling. Press **K** again to stand for half an AP.
Walking stands up first, and the route cost includes it.

Hold **Shift** over a visible wall or prop to preview a direct shot.
**Shift-click** to fire. Map shots roll at Standard accuracy. Check both owners
and the highlighted area before breaking a utility. The preview shows
gunfire and impact scrutiny separately.

**Right-click** a visible tile for its actions, AP costs and property details.
Hover an action to preview it. A grey row marked × is unavailable. Click
outside the menu, right-click again or press **Esc** to dismiss it.

Hold **R** and click a neighbour to shove for 2 AP. Check the landing first.
Right-click a rail to break it for 2 AP, or **Shift-click** the edge to shoot it.
Right-click adjacent open air or an open hatch and choose **Drop** to descend
for the cost of a step. Dropping and landing in a permanent pool each reduce
the effective fall by one storey. One effective storey costs 2 HP and 1 AP
to stand. Two cost 6 HP, and three or more cost 12 HP. Survivors of these
longer falls lose a turn.

Cyan crosses mark controls. Hover and press **F** to operate one underfoot
or alongside the agent for 1 AP. Press **T** to delay the active agent.
Hover or use the keyboard cursor to inspect properties and status. Green
brackets show a passage opening, red brackets show one closing and amber
dashes show how far a noise could carry. See the [section audit](docs/design/playtests/terrain-audit.md#scripted-mission-audit)
for the automated playtests across both wings of every area type.

Try the privacy curtains, sliding shelves, bridge spans, drains and public
address terminals. An ordinary door opens on entry for an extra 0.5 AP.
Open the shutter directly or at the console, take a lift or vent steam into
the lobby. **X** uses the stairs or lift underfoot. The view follows the
agent across floors. Lobby lifts serve the first two levels. Take the stairs
to reach higher galleries. Pump Street front keeps its original stair location.

Overhead walkways cut away when they obscure the squad below. Click through
the opening to select the lower floor. **Page Up** or **,** steps up one floor.
**Page Down** or **.** steps down one. The selected deck and those below stay in view.
**Home** restores automatic cutaways while preserving zoom and rotation.
Hover over the entrance desk and original objective sites for clues.

Press **Y** to center the view on the active agent and their floor while keeping the current
zoom and rotation. The mint ring follows the agent as they move. The lower
left panel shows remaining AP, including partial points.

Press **H** for controls and the map key. **L** opens the combat log. Browse
older and newer entries with **[** and **]**, and close either panel with
**Esc**. Hold **Ctrl** while scrolling to step between floors without zooming.

With panels closed, press **Esc** for the mission menu. Choose **Restart
mission** (**R**) and confirm with **Enter**, or cancel with **Esc**.
Choose **Key bindings** (**B**) to change keyboard shortcuts for missions,
the city and the menu. Choose an action by clicking it or use left/right to page, up/down to choose and **Enter** to edit. Press the new key. Conflicts
within the same screen are rejected. **Defaults** resets all bindings.
The game stores overrides in `saves/controls.json`, separately from campaign
saves. **Esc**, **Enter** and the mouse gestures stay fixed.

The mission menu also sets how fast enemy turns play (**E**) and whether the
camera follows turns (**C**). These are kept in `saves/settings.json`.

During a mission, **V** toggles ambient sound and **N** toggles steady
lighting. Both choices last until you quit. When the squad sees any
creature, the room tone changes and shadows drift. These cues
fade after contact and have no effect on sight or movement.

The HUD uses Fira Sans under the [SIL Open Font License](crates/game/assets/fonts/FiraSans-License.txt).

The tactical HUD matches each agent to their service number. The painted
master sheet is [squad-v1-agy.jpg](art/portraits/squad-v1-agy.jpg), with
the [portrait brief](art/portraits/squad.txt) alongside it. Read the four
512 × 512 quadrants left to right, top to bottom. Trim two pixels from each
edge of each quadrant and resize to 96 × 96 with Lanczos filtering. Save
the results as `01.png` through `04.png` in `crates/game/assets/portraits/`.

## 3D models

The editable Sculta scenes are in `art/sculta/`, and the humanoid rig and walk
cycle are in `art/bonedry/`. Bevy loads the shipped GLBs in `crates/game/assets/models/`.
To regenerate the Sculta models, run `scripts/build-models.sh` with Sculta, Python 3, and
BoneDry on your path. Set `BONEDRY` to the executable path to use a local
BoneDry build, including the WASM CLI from its source checkout.

The Glasshouse cases and foliage use the [Blender library](art/blender/mesh.py).
Run `scripts/build-art.sh glasshouse` with Blender 5.3.1 on your path to rebuild
the five GLBs. Use `scripts/build-art.sh city` for the two groups of landmark
ornaments. Run `scripts/build-art.sh --check` with the same Blender version
to compare a fresh export byte for byte. Players only need the shipped assets.

Ship a single GLB per figure. Bevy applies status colors to the named accent
material while reusing the mesh and rig. The asset tests check that the shipped
GLBs match the runtime list and check duplicate geometry and texture bytes.
Run `scripts/build-models.sh --scenery` to rebuild just scenery. Ship the
generated PNGs beside the GLBs. Shared atlases use relative paths, and
paving motifs load separate colour and linear roughness maps. Keep the
named material slots in `models/scenery_finish.rs` intact.
See [fitting dimensions](docs/design/fittings.md) for the tactical catalogue.
Keep rendered playtest previews out of Git.

After rigging, `scripts/texture_figures.py` bakes color and roughness maps into
the figures, helmets and packs. It uses the Python standard library.
Edit the surface patterns and material mapping there, and the base paint in
Sculta. Texture coordinates follow the mesh through animation. Status colors
multiply the surface pattern.

The squad shares a navy uniform and ivory armor. Service numbers 01–06 attach
to the vest. Only the status bands change color during play. `models/gear.rs`
lists what each loadout puts on: the helmet sets the shape of the head, and
the suit or a specialist pack sets the bag. `python3 scripts/build_visors.py`
builds the visors and mirrors that fit over the helmet shells.

Each agent has a distinct build, breathing pace, glance and lean. The
animation layer in `crates/game/src/models/motion/stance.rs` keeps those
traits independent of equipment. Separate upper body and leg pivots let
the agent shift weight and step into a turn.

Human combatants show fatigue, an uneven stride and wear as they lose HP
relative to the mission start. Rebuild the worn texture maps with
`python3 scripts/texture_figures.py --wear-only crates/game/assets/models/{squad,enemy}.glb`.
The intact and worn finishes use the same atlas layout.

Civilian builds, faces and accessories in `crates/game/src/models/people.rs`
depend on public ID and occupation. They stay on the same rig during
evacuation. Staff keep their transit uniform.

Run `scripts/build-models.sh --civilians` with Sculta and Python 3 to rebuild
civilian heads, hair, clothes and accessories, along with the Window that
shares them. It keeps the skeleton and clips from the shipped GLBs and blends
reshaped clothes across the same joints. Civilians wear a fitted jacket,
tapered trousers and shoes from `civilian.sculta`. The squad and enemies
keep the padded shapes in `body.sculta`.

For changes to civilian poses, joints or garments that need new bindings,
run `scripts/build-models.sh --civilian-rigs` with BoneDry. This rebuilds
the public, staff and press rigs and the matching Window model. The fall
clips start in `art/bonedry/falls.bd` and get their poses in
`scripts/rig-figure.py`. The civilian hair source uses operators supported
by Sculta 0.5.1. The shipped figures were built with that version and
BoneDry 0.2.0, then repacked with `scripts/build-models.sh --civilians`.

Edit the attachments in `art/sculta/gear/`. Run `scripts/build-models.sh --kits`
to rebuild the helmets, packs and service numbers using Sculta and Python 3.

Run `scripts/build-models.sh --district` with Sculta and Python 3 to rebuild
the market shopfronts, posters, recycling bins, pavement inlays and litter.
The shops belong to existing kitchen walls. Street furniture sits beyond
the walkable kerb.

Pump Street's wind moves named GLB parts in `crates/game/src/atmosphere.rs`.
When editing a planter or stall, keep its node names and attachment points
in sync with that file. Pollen, falling leaves, dust and station lights
belong to their map cells. Remembered cells keep their last pose and hide
those effects. Calm shoppers look toward nearby stalls and gesture using
the shared rig in `crates/game/src/models/motion/idle.rs`.

Scenery damage follows health changes in the displayed grid. The code in
`crates/game/src/destruction/` copies mesh handles before a stall or wall
becomes rubble, then animates those parts and adds material-specific debris.
When changing scenery models, check the node names in `collapse.rs` and
the crack positions in `wear.rs`. Debris has no effect on movement or cover.

## Status

Campaign prototype. The opening chapter leads into a campaign of daily cases, with six contracts, research, equipment, captives and headquarters restoration. It has no ending yet. The question is whether the political consequences of a mission stay fun from one mission to the next. See the [current milestone](AGENTS.md#current-milestone-campaign-prototype) for its scope and the [rules ledger](docs/design/implemented.md) for what is built.
