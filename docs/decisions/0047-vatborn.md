# 0047. Vatborn field study and escape

- Status: playable study and campaign incident
- Date: 2026-12-21

## Scope

Use [Vatborn C](../../art/concepts/creatures/README.md) to test the silhouette and timing of a mid-sized, one-cell Amarant brute. The heavy arm bears weight during movement. Its fist meets the existing melee contact cue. The lighter hand counterbalances the swing. Pose, reach and stance are visual only.

The [enemy roster](../design/enemies.md) makes a destroyed Vatborn Amarant property. Charge the same collateral ledger as the Bulwark once per body. The study uses 8 HP and a provisional 25 collateral. Movement, the melee roll and initial damage follow the ordinary rules. Neither the Bulwark plate nor its electrical vulnerability transfers to the Vatborn.

## Heavy forearm

Both attacks use the normal melee roll and deal 4 damage. Heavy Punch throws the survivor one tile. Haymaker can throw them two tiles, giving the player a reason to move before the next strike.

At the end of its turn a Vatborn facing an adjacent visible opponent winds up against their cell. Use the ordinary melee target order, preferring the lowest unit ID. Mark the cell with a red X and hold the arm up. On its next activation the brute commits to that tile. An eligible opponent who steps into the tile can take the hit. If there is no visible opponent in reach on that tile, the brute loses the swing and ends its turn. Knockdown, going prone and displacement interrupt the wind-up.

A heavy body or heavy armour reduces the throw by one tile, even if the target has both. The Vatborn itself is heavy. A fully resisted punch deals its normal damage and leaves a standing target upright. A miss, a lethal blow or an immovable target causes no throw. Use the shared [displacement and fall rules](0036-interactive-terrain-forced-movement-and-falling.md) for each tile.

- Open ground leaves the victim [prone](0009-statuses.md). The 1 AP recovery keeps the victim in play while making their position matter.
- A barrier takes 2 damage and the victim takes 2 more and suffers knockdown. A broken obstacle can give way on that step. The throw ends there.
- A collision with another unit costs both 2 HP. Each eligible survivor lands prone. Civilians use the existing injury rules.
- A fall ends the throw. Effective height determines damage and posture. Live water overrides prone with knockdown.

Show the danger for an adjacent Vatborn, drawing a dashed path only when the landing is known. The heavy impact sound and flight begin at fist contact. The simulation resolves the command independently of playback.

## Replay

Start the study with `cargo run -- --section vatborn`. Tactical v18 and campaign v16 store the impact rules per attempt. The study uses the site key `vatborn` and unit kind tag 7. With both `prone_landings` and `haymakers` enabled, the current rules apply. The intermediate study used only `prone_landings` and threw two tiles on every hit. Missing `prone_landings` preserves the earlier fall table and ordinary Vatborn hits, including after an older campaign is saved again.

## Isolation Wing escape

**Campaign amendment, 2026-12-22.** Starting on day 4, take the first ordinary incident slot with Terrace ward available and no Two Taps call or introductory rescue due. Never evict a case or open a district under inquiry. Use the Amarant research laboratory’s Isolation Wing, the normal two-day deadline, and the existing invitation and outside team rules. Offer the case once. It requires no spread or prior study.

Use Combat so the squad has to clear the wing and bring the operation to a successful close. Replace the first ordinary enemy in its existing patrol slot with one Vatborn. Keep its initiative and route. Skip Stoker placement for this case. Ordinary spread effects still apply. The standalone study awards no evidence.

A victory recovers one body automatically. A loss or an expired call awards nothing. Keep the usual 25 collateral for destruction in either case where the creature dies. Choose custody first, then file under the ordinary disclosure rules. Players can revise the choice up to filing. The decision takes effect once when filing succeeds.

| Custody | Additional payment | Amarant standing adjustment | Evidence |
| --- | ---: | ---: | --- |
| Return | 15 | +3 | Amarant takes the only body |
| Retain | 0 | −13 | Unlock [U3](../design/research.md#vatborn-tissue) |

A normal victory earns 10 standing. Retaining the body cancels that gain and costs 3 more, so the result before other losses is 10 − 13 = −3. Returning it gives 10 + 3 = 13. The preview includes losses and other settlement effects. The recovery fee is separate from the base fee reduction under alarm. These values are tunable.

Journal 23 records the first eligible day, custody at filing and the study order. On upgrade, leave existing calls a full incident lifetime before the case can open. Tactical recording 24 records the escape separately from the standalone study. Reopening an unfiled result asks for custody again.
