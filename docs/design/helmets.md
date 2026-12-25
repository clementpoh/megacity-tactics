# Helmets

[Design guide](README.md) · [Equipment today](equipment.md#what-you-can-play) · [More gear to buy](gear-range.md) · [Friends and allies](alliances.md)

**Proposed. Nothing here is built.** On 2026-12-25 Clement agreed to a helmet slot whose helmets change what an agent senses, not how much damage they take. The list, makers and numbers below are Claude's draft for him to look over. Building comes after [alliances](alliances.md#order-of-building).

## The rule

**Each agent gets a seventh slot for one helmet. A helmet changes what its wearer sees or hears, and every one except the standard helmet gives something up.**

No helmet adds armour. There are [no separate head hits](equipment.md#in-the-fight), so an armoured helmet would only be a second vest, and everyone would wear the best one.

## The six helmets

Everyone normally sees 8 tiles, in the five directions of their [front arc](../decisions/0019-facing-and-sight-arcs.md).

| Helmet | Maker | Price | What it gives | What it costs |
| --- | --- | ---: | --- | --- |
| **Standard helmet** | Greaves Ordnance | Free | Nothing | Nothing |
| **Range visor** | Greaves Ordnance | 15 | Sees 10 tiles | Sees only the three directions ahead |
| **Tunnel helmet** | Caisson Syndicate | 15 | Mirrors show every direction, so nobody can flank the wearer | Sees 5 tiles |
| **Flash visor** | Pax Mutual | 15 | Flash canisters don't dazzle the wearer | Sees 6 tiles |
| **Listening headset** | Panorama | 15 | Marks footsteps the squad can't see, up to 6 tiles away | Gunfire drowns it out. A flash or explosion hurts the wearer's ears |
| **Thermal visor** | Wellspring Authority, friends only | 30 | Sees people through steam, up to 4 tiles away | Sees 6 tiles, and never sees Silt |

Friends and allies pay less, on the [usual scale](gear-range.md#prices). The standard helmet never runs out, so a player who ignores the slot loses nothing.

## When you would pick each one

- **Range visor: the scout.** It spots a patrol two tiles before the patrol can spot the wearer. No gun reaches past 8 tiles, so it finds targets and doesn't add shots. The wearer is easier to flank.
- **Tunnel helmet: the one in front.** It suits corridors, corners and creatures that close in. It is a poor match for a rifle, which is best at 8 tiles.
- **Flash visor: the one who goes in.** A teammate throws a flash into the room and the wearer walks in with full AP and Guard. The thrower already looks away, so it helps everyone else.
- **Listening headset: the quiet mission.** It works for as long as the squad keeps to knives, batons and suppressed pistols.
- **Thermal visor: the steam user.** Everyone already carries a steam canister. The wearer can shoot out of the cloud while people outside can't see in.

## How they look

The [field uniform](../../crates/game/src/models/gear.rs) uses all four models in `art/sculta/gear/` as visual variants. No armour and the vest use patrol, composite and the Watcher’s coat use recon, plate and bulwark plate use ember, and the sealed suit uses iris. These appearances have no effect on sight. Clement suggested on 2026-12-25 that one helmet should use the scout model. The matches are Claude's proposal.

| Helmet | Model | Why it fits |
| --- | --- | --- |
| **Standard helmet** | `helmet-patrol` | What an agent in the default vest wears |
| **Range visor** | `helmet-recon`, the scout helmet | It is the scout's helmet, and its narrow slit suits a view that only looks ahead |
| **Tunnel helmet** | `helmet-ember` | A broad brim and a ridged top, like a miner's hard hat. It needs small mirrors under the brim |
| **Listening headset** | `helmet-iris` | It has a large disc over one ear |
| **Flash visor** | New | The patrol helmet with a dark, mirrored visor would do |
| **Thermal visor** | New | The patrol helmet with a single amber lens would do |

A different shape shows from the tactical camera who can see what, without opening a panel.

## Finer rules

**Sight**

- **A shorter view limits everything that needs the wearer's own sight:** shots, Guard and throws. Teammates still share what they see with the player, as now.
- **A changed arc counts everywhere the arc does today,** flanking included. A riot shield still covers its usual front half.
- **The tunnel helmet doesn't widen Guard.** Guard still covers the front arc. Seeing behind you also means a flash behind you dazzles you.

**Listening headset**

- **It marks tiles at the start of the wearer's turn,** wherever someone out of sight has moved since their last turn. A floor up or down counts as 4 tiles, like other [noise](../decisions/0025-civilians-flee-violence-and-noise.md).
- **A mark doesn't say who it is.** Civilians and enemies sound the same, so it never gives away a hidden Window. It gives no sight, and nobody can shoot by it.
- **Whoever stands still makes no sound.** The [Quiet Hours](armed-groups.md) never make any, which suits their name.
- **A shot, flash or explosion within 8 tiles drowns it out,** so the wearer's next turn has no marks. Suppressed shots don't.
- **A flash or explosion that close also costs 1 AP** from the wearer's next turn, on top of the 2 AP from seeing a flash.

**Thermal visor**

- **It works through steam, not through walls or burning oil.** The oil's heat hides whoever is behind it.
- **The wearer can shoot what they see.** Bullets already pass through steam.
- **Silt are as cold as their water,** so the wearer needs a teammate to see them. The visor's card says so before anyone picks it.
- **Everyone else is warm, hidden Windows included.** The visor must never show [who is a Window](../decisions/0021-windows-turning-and-shared-sight.md).
- **[Linked sights](research.md#what-you-can-research) can't pass on what it sees through steam.** Otherwise one visor would let the whole squad fire from inside a cloud.

## What changed from the first ideas

The first four came from the chat on 2026-12-25. Checking them against the rules changed three things.

- **Thermal no longer sees through smoke.** The only smoke in the game comes from burning oil, and seeing past a fire by its heat makes no sense.
- **Thermal got a second cost.** Most missions have no Silt, and steam canisters are free, so missing Silt alone was too cheap.
- **The headset needed a new rule.** Enemies and civilians hear noise today, but the squad doesn't. Its cost had to change too, because no enemy throws a flash yet.

## What it touches

- **The equipment screen** gets a seventh frame, and [saved kits](equipment.md#the-equipment-screen) remember the helmet. Kits and agents from older saves get the standard one.
- **Two models are new,** the flash visor and the thermal visor. The other four [exist](#how-they-look). All six helmets need item pictures.
- **A helmet is ordinary gear otherwise.** It drops when its wearer dies, can be taken for 1 AP and can be lost. A downed agent sees and hears nothing.
- **Two uncanny knacks come close:** [Heat Sense and Bad Feeling](knacks.md#unsettling-veterans). They stay different. Heat Sense outlines a Stoker in its own steam and Bad Feeling warns of a horror nearby, but neither gives a target to shoot at. The thermal visor does, within 4 tiles.
- **Patrols don't wear them at first.** A Pax patrol with flash visors would be a fair answer to a squad that relies on flashes, once patrols carry flash canisters themselves.

## Risks

- **A seventh choice for each agent.** Up to six agents means six more slots to look at, right after 18 new items. The free standard helmet and saved kits are there to keep it optional.
- **Steam with a thermal visor could be too strong.** The 4 tile limit is the first number to change if it is.
- **Headset marks could clutter a crowded map,** because civilians walk about too. If so, mark only the nearest three.
- **The range visor could become the default.** Seeing further is always useful. If everyone wears one, take it back to 9 tiles.

## Order of building

1. **The slot, with the standard helmet, range visor and tunnel helmet.** These two only change how far and which way an agent sees.
2. **The flash visor and listening headset.**
3. **The thermal visor,** last because it changes who can shoot through steam.
