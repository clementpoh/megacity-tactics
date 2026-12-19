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

1. Count every witness and every civilian injured by a blast. Each contributes 10 to the base bill. A press member counts twice in each category. A civilian can be injured and a witness. Repeat injuries add no further charge. An existing injury counts even if a Window later turns. Multiply by the final scrutiny band (0–2 ×1, 3–5 ×1.5, 6 or more ×2). Apply the filing choice to this total.
2. Total property and utility losses separately by owner. Each outside owner with at least 100 in losses gets compensation equal to one tenth of their total, rounded down. Apply this once regardless of disclosure. Host losses affect standing only. For a host wall worth 50 with another owner's main worth 200, the host penalty is 1 if requested or 2 uninvited. The utility receives 20.
3. Apply host standing (+10 victory or −10 defeat, less one per full 50 host damage if requested or 20 if uninvited). Opening a new incident locks in its invitation. At +6 or higher the host requests assistance. At −6 or lower it treats entry as uninvited. Otherwise keep the seeded invitation. Bureau standing and the ties between outside factions stay separate. An ignored call still costs 3 standing.
4. Add mission heat and any disclosure heat. Resolve threshold crossings before daily decay. Crossing 12 costs 60 funding. Crossing 18 closes the district for three days including the mission day. Both can trigger together. End the day, decay heat by 1, pay the 15 grant, finish due work and settle incident deadlines before opening the next case.

For example, starting from 10 heat with 1 mission heat and one ordinary witness gives a suppression bill of 20. Suppression leaves 10 heat after decay. Selective disclosure costs 10, reaches 12, triggers a 60 cut and leaves 11 heat. Publishing reaches 14 and leaves 13 heat after the same cut. The cheapest filing can be expensive overall.

The daily grant was 20. At 15, starting with 200 and spending 70 + 50 + 90 + 110 = 320 takes (320 − 200) / 15 = 8 grants. Starting the Workshop first cuts the final job to one day, so the grant-only route finishes after nine waits. This changes pacing without eliminating a recovery route. Check debt and missed-case frequency in human playtests.

## Tactical accounting

- All six objectives fail on squad elimination, including simultaneous losses. Resolve end-of-round hazards before scoring occupancy. Start another round only if the mission continues. A final round still counts fire and blasts. The first duration charge applies on reaching round seven.
- Enemy approach and melee selection require personal sight or a turned Window sharing sight. A frontal melee attack hits at 80%, a flank at 100% (80 + 20). Both cost 2 AP. The hover preview reports the chance.
- Check sightings on deployment, on press arrival and after accepted orders. A refusal advances only the replay tick. Silt and turned Windows are horrors. Human patrols can cause fear through violence. Generated sections only place a hidden Window alongside a source of horror.
- Noise adds the loudest level in each round, 1 for shots or 2 for blasts. Each burst system adds 2 independently. The first injury to a civilian adds 1 scrutiny, doubled for press. These adopt the horror rule and accidental injury costs from ADR 0028. Civilian HP, deliberate harm and death remain outside this implementation.
- Amarant can prioritize injured, fleeing bystanders on its floor. Staff designated for rescue remain excluded. During infiltration reporters cannot spawn on or walk through the courier's west exit.

## Compatibility and verification

Campaign journal version 4 distinguishes the three filings. Old debrief entries mean suppression. Versions 2 and 3 are replayed under current rules and upgraded on successful save only if validation succeeds. Balances can change when replaying earlier grants. A changed starting state, tactical hash or impossible work order can prevent loading. Preserve the old file and use its original build in that case. Tactical command recordings remain separate.

The rules ledger links the scenarios. Run `scripts/check.sh` and `cargo test -p megacity-tactics --test section_runs -- --nocapture`. The scripted missions know the map. They test completion and replay, with idle squads as controls. They cannot establish human difficulty.
