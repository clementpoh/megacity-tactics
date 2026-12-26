# 0035. Mission consequences and disclosure

- Date: 2026-12-19
- Status: Implemented for playtesting. All numeric values are provisional.

## Why

Previously the Bureau always paid for silence. The campaign displayed standing without using it to decide who would invite the Bureau back. A player could fund every office project by waiting seven days. The new rules let the player trade money for exposure, give hosts a reason to change their response and preserve an affordable way to recover from debt.

## What the player knows before committing

The results screen lists outside claims, witness and injury costs, and the change in host standing. Each filing button previews the suppression charge, total heat added, projected funds and district heat after the day passes. The forecast runs the same debrief on a copy of the campaign. It includes any grant or funding cut and flags an inquiry or exposé.

| Filing | Key | Suppression charge | Extra heat |
| --- | --- | --- | --- |
| Suppress | Enter or 1 | Full bill | 0 |
| Selective disclosure | 2 | Half rounded up | 1 |
| Publish | 3 | 0 | 3 |

If the bill is zero there is only a file button. The extra heat is a campaign consequence. It cannot summon reporters to a finished mission or increase the price quoted for that mission.

## Settlement order

1. Count every witness and every civilian injured by a blast. A witness contributes 5 and an injury 10 under [ADR 0038](0038-campaign-pressure.md). A press member counts twice in each category. A civilian can be injured and a witness. Repeat injuries add no further charge. An existing injury counts even if a Window later turns. Multiply by the final scrutiny band (0–2 ×1, 3–5 ×1.5, 6 or more ×2). Apply the filing choice to this total.
2. Total property and utility losses separately by owner. Each outside owner with at least 100 in losses gets compensation equal to one tenth of their total, rounded down. Apply this once regardless of disclosure. Host losses affect standing only. For a host wall worth 50 with another owner's main worth 200, the host penalty is 1 if requested or 2 uninvited. The utility receives 20.
3. Apply host standing (+10 victory or −10 defeat, less one per full 50 host damage if requested or 20 if uninvited). Opening a new incident locks in its invitation. At +6 or higher the host requests assistance. At −6 or lower it treats entry as uninvited. Otherwise keep the seeded invitation. Bureau standing and the ties between outside factions stay separate. An ignored call still costs 3 standing.
4. Add mission heat and any disclosure heat. Resolve threshold crossings before daily decay. Crossing 12 costs 60 funding. Crossing 18 closes the district for three days including the mission day. Both can trigger together. End the day, decay heat by 1, pay the 10 grant, finish due work and settle incident deadlines before opening new cases.

For example, starting from 10 heat with 1 mission heat and one ordinary witness gives a suppression bill of 10. Suppression leaves 10 heat after decay. Selective disclosure costs 5, reaches 12, triggers a 60 cut and leaves 11 heat. Publishing reaches 14 and leaves 13 heat after the same cut. The cheapest filing can be expensive overall.

[ADR 0038](0038-campaign-pressure.md) replaces the 15 daily grant with 10 and pays 20 per win before charges, reduced to 10 if secrecy was at most 40 at dispatch. With the Workshop first the grant-only route now takes (290 − 200) / 10 + 1 = 10 days. The debrief also forecasts secrecy, spread and payment after any Senate obligation.

## Tactical accounting

- All six objectives fail on squad elimination, including simultaneous losses. Resolve end-of-round hazards before scoring occupancy. Start another round only if the mission continues. A final round still counts fire and blasts. The first duration charge applies on reaching round seven.
- Enemy melee selection requires personal sight or a turned Window sharing sight. A frontal melee attack hits at 80%, a flank at 100% (80 + 20). Both cost 2 AP. The hover preview reports the chance.
- Check sightings on deployment, on press arrival and after accepted orders. A refusal advances only the replay tick. Silt and turned Windows are horrors. Human patrols can cause fear through violence. Base sections pair a hidden Window with a source of horror. Spread can add a dormant Window under ADR 0038.
- Noise adds the loudest level in each round, 1 for shots or 2 for blasts. Each burst system adds 2 independently. The first injury to a civilian adds 1 scrutiny, doubled for press. These adopt the horror rule and accidental injury costs from ADR 0028. The [civilian casualty amendment](0028-rules-consistency-fixes.md#implementation-status) extends this accounting to HP, harmful shoves and death.
- Amarant can prioritize injured, fleeing bystanders on its floor. Staff designated for rescue remain excluded. During infiltration reporters cannot spawn on or walk through the courier's west exit.

## Compatibility and verification

Campaign journal version 4 introduced filing choices. Older debrief entries mean suppression. See [ADR 0038](0038-campaign-pressure.md) for journal upgrades, historical prices and tactical recordings. An incompatible layout, hash or work order can prevent loading.

The rules ledger links the scenarios. Run `scripts/check.sh` and `cargo test -p megacity-tactics --test section_runs -- --nocapture`. The scripted missions know the map. They test completion and replay, with idle squads as controls. They cannot establish human difficulty.

## Standalone recipient trial

On 2026-12-22 we agreed to test who receives a selective filing before changing campaign rules. A single middle price tells us little about whether players value assistance, source protection or political cover. [The Glasshouse files](../design/playtests/disclosure.md) hold the evidence and mission results fixed for three debriefs. Suppress and Publish remain available on the same screen as the three selective routes.

Pax receives a named referral for help on the next investigation. Panorama exposes misconduct with a redacted story. The Senate seals a brief in exchange for funds and limited protection against an exposé. The trial previews the account, standing, funding, heat and secrecy before filing and retains earlier accounts through the last report. The [trial settings](../design/playtests/disclosure.md#trial-settings) keep Pax’s scrutiny reduction, Panorama’s story and immediate Senate protection for comparison.

## Campaign recipients

Agreed 2026-12-23. Keep the three prices. With witness testimony, let the player decide who receives a selective filing. Apply the [five standing changes](../design/campaign.md#who-gets-the-testimony) to the actual host and named factions before opening new cases. Combine changes when a faction plays both roles. An injury-only bill gives no testimony, standing change from filing or new support.

Use the next settled mission for all three offers so the player can plan around them even when the next case is in another district. A Pax referral identifies the source and removes up to 2 mission heat before checking thresholds. Keep the scrutiny band, existing heat and filing surcharge. Panorama protects the source and pays up to 10 of the priced witness charge, leaving at least the separately priced injury charge. The Senate pays 10 on receipt of a classified brief regardless of victory, then absorbs up to 30 of the next mission’s exposé cut. The inquiry still applies.

Resolve pending support once after validating the report and custody. Show the amount saved even when zero. Discard any unused balance before granting fresh support. A wait, preview, refused command or restart spends nothing. The [tunables](../../crates/sim/src/disclosure.rs) are provisional. No patient record or specimen changes hands through testimony.

Journal 26 records the route on the filed report. Replaying decisions rebuilds outstanding support. Earlier generic filings remain as filed, without retroactive changes to funding, standing or invitations. Tactical commands and recordings are unchanged.
