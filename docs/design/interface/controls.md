# Controls and keycaps

**[Continuity Charter · Start and dispatch](../continuity-charter.md#start-and-dispatch)** — On the city map choose Charter to open the long campaign, then Operations to set the clock speed.

[Design guide](../README.md) · [Key map](#key-map) · [City and debrief](#city-and-debrief) · [Keyboard navigation](#keyboard-navigation) · [Keycaps](#keycaps)

These are the default bindings. Press **H** in a mission to check the active shortcuts. See [tactical UX](tactical-ux.md) for previews and feedback. [Proposed shortcuts](proposals.md#proposed-shortcuts) are listed separately.

## Title screen

Click an option or use **↑**, **↓** or **Tab** to select it and **Enter** or **Space** to confirm. **Esc** leaves a submenu. **Settings** changes sound, title animation and fullscreen for the current session. Tactical key bindings stay in the mission pause menu.

**New Campaign** opens a three-page briefing before the tram stop. **Enter** turns the page and begins from the last one. **←** and **→** also move between the buttons, which include **Skip briefing** on the first two pages. **Esc** goes back a page, then to the menu. No save is created until the campaign begins.

**Developer Playtests** opens standalone scenarios without selecting a save. Choose **Political missions** for checkpoints or use **Next page** to browse the other studies. Press **Esc** at the tram stop to leave the standalone Morning Shift.

## Key map

| Action | Default |
| --- | --- |
| Move or use the primary action | Left click |
| Inspect property, compare actions, break a rail, drop, throw a canister, place a charge or take dropped gear | Right click |
| Operate a fixture / use stairs or a lift | F / X |
| Shove / direct map shot, finish a down enemy, or strike a civilian | R + click / Shift + click |
| Preview sight | Hold Alt |
| Quick, Standard, Aimed / Sidearm / Guard | 1, 2, 3 / 4 / G |
| Turn / delay / end turn | Q and E / T / Space |
| Skip an enemy turn | Hold Space |
| Cycle visible enemies / focus agent / objective | Tab / Y / O |
| Start tile cursor / open actions / confirm | Enter |
| Move cursor or select action | Arrows |
| Pan / rotate / zoom | WASD or arrows / Z and C / wheel or minus and equals |
| Select floor / automatic cutaway | Ctrl-wheel, PageUp and PageDown, comma and period, or the up and down buttons by the floor name / Home |
| Map overview | M |
| Controls / log / log pages | H / L / left and right brackets |
| Mute / steady lighting | V / N |
| Put a belt item away, close a panel, or open the mission menu | Esc |
| Change keys / restart from the menu | B / R followed by Enter |
| Enemy turn speed / camera follows turns, from the menu | E / C |

## City and debrief

The city map uses 1 to 4 to answer a district call (with squad review for personal rescues or more than four ready agents), I for the selected incident, L for landmarks, M for correspondence and B for headquarters. E opens [equipment](../equipment.md#what-you-can-play) from squad review or an agent's file, where up and down choose a slot, Enter opens it, arrows choose one of its cards and Enter equips it. P buys one more of an item that is for sale. K opens the [saved kits](../equipment.md#the-equipment-screen), where up and down choose one, Enter gives it to the agent or saves a new one, and X twice deletes it. While a kit is being named, every key types. Esc goes back to the slots, left and right change agent there, and E closes it from anywhere. Press 2 on the headquarters ledger to open the [Senate review](../campaign.md#senate-review). At headquarters, **Tour** or Enter on the restoration ledger shows the whole building. Left and right cycle through the overview, the nine rooms in the house and each completed level below. Left from the overview jumps to the last stop. Enter follows the displayed [room shortcut](../campaign.md#headquarters). Esc from the review, tour or Field evidence returns to the ledger. On other screens, left and right page through the active panel. Esc returns to the map. Space waits on the map. Enter opens [Playtests](../../../README.md#playtests) on the map and files the default report at a campaign debrief. In a trial, Esc then Enter returns to the picker. Opening a file allows dispatch only when the active case belongs to that property. On any other file, 1 takes gear and 2 finds evidence in a [raid](../campaign.md#raids), and both open squad review first. Esc there returns to the file.

When a [day passes on the map](../campaign.md#watching-a-day-pass), any key or click skips to the morning. That press does nothing else.

At headquarters, **Directory** opens the five groups of desks. Select **Applicant** under Personnel to review a hire. Esc from the directory returns to the ledger.

The [field team report](../soldiers.md#in-the-campaign) scrolls with the wheel, **Page Up** and **Page Down**, or **,** and **.** using the floor bindings. The filing choices stay in place.

At a campaign debrief with a bill, **1** or **Enter** suppresses, **2** selects disclosure and **3** publishes. If there is testimony, **2** first opens the [recipient previews](../campaign.md#who-gets-the-testimony). File with **1** for Pax, **2** for Panorama or **3** for the Senate. **Esc** or **Back** returns to the prices and keeps any pending custody choice. An injury-only bill needs no second selection. A zero bill has one **File report** button.

The [campaign opening](../opening-chapter.md#play-the-connected-campaign) uses **1** or **2** for leads, **Enter** for the first option and **Esc** to restart the investigation. After filing, leave HQ with **Esc**, then press **4** for the inspector rescue or choose the competing case.

## Keyboard navigation

Enter starts the tile cursor on the active agent. Arrows take orthogonal steps aligned to the camera, so every tile is reachable even at a diagonal camera angle. Floor keys move the cursor vertically. Enter opens the tile actions, arrows select and Enter confirms. Esc returns to the cursor, then to camera control. Hold Alt on a destination for sight. The binding editor uses up and down to select a row, left and right to change pages and Enter to start capture.

The [mission controls decision](../../decisions/0034-section-operations.md) covers the interaction and restart behaviour.

## Keycaps

The title screen, the Morning Shift, city controls, Playtests, mission panels and filing choices use the same [keycap component](../../../crates/game/src/keycap.rs). Each shortcut takes its current key from the [binding registry](../../../crates/game/src/controls.rs). The caption stays separate, so rebinding updates the key and a literal bracket remains a single key. Click-only actions have no keycap. Captions never spell a key as text such as [1] or Esc. A test on the game source checks this.

The ivory Fira Sans Bold label sits on a dark petrol key with a raised lower edge. Wider names such as Backspace expand the key. Arrows and mouse buttons use drawn symbols. A plus sign means hold the key while clicking or scrolling. “Then” means press the keys in sequence. The compact style saves space in help and smaller windows. Hover lights the rim in mint, pressing fills the key, and disabled shortcuts stay dim. The parent button owns the click. Keycaps only display input and add nothing to saves or recordings.
