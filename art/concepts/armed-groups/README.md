# Gangs and private forces

[Concept art](../README.md) · [The groups](../../../docs/design/armed-groups.md)

**The [line-up](lineup-v1-agy.jpg) and the [Evenhand branch](evenhand-branch-v1-agy.jpg) are painted.** Clement agreed to these on 2026-12-25. The clothes, hats and patches in the game are Claude's designs and were never painted, so the line-up comes first: it decides whether they are worth more detail before anyone polishes the models.

| Study | What it must settle |
| --- | --- |
| [Line-up](lineup.txt) | Whether the five look like they live in this city, and whether each one reads in grey and from above. Compare it with the [current models](models-v1-local.jpg) |
| [Evenhand branch](evenhand-branch.txt) | Whether the lender looks kind first and wrong second. The coats on the hooks must be findable, not obvious |

## Line-up v1

The hats, colours, patches and order follow the prompt. Before modelling from it:

- The debt collector's account book hangs at the hip. The prompt asks for it at the back.
- The night guard and the mercenary both wear a brimmed helmet with a crest. Check that they stay distinct in grey and from above. The guard's helmet should be smooth with one narrow ridge, and the mercenary's crest low.
- The prompt asks for mixed ages, builds and complexions, but the five look much alike. Vary them in the models.

The greyscale and overhead checks have not been done.

## Evenhand branch v1

Picked for the shop and its mood: the tea and the family read first, and the coats in the shaded doorway second. Where it differs from the prompt:

- The back door stands wide open. The prompt asks for a hand's width.
- The cream bands on the bowlers barely show. Take the coat and hat from the line-up.
- The entrance is wider than the narrow shopfront described.

## Commands

Run them from the repository root, the line-up first:

```sh
python3 scripts/agy_image.py art/concepts/armed-groups/lineup.txt art/concepts/armed-groups/lineup-v1-agy.jpg \
    --image art/concepts/armed-groups/models-v1-local.jpg "current game models" \
    --image art/concepts/morning-shift/faction-staff-v1-agy.jpg "proportions and finish"
python3 scripts/agy_image.py art/concepts/armed-groups/evenhand-branch.txt art/concepts/armed-groups/evenhand-branch-v1-agy.jpg \
    --image art/concepts/pump-street/morning-v1-agy.jpg "street" \
    --image art/concepts/morning-shift/residents-v1-agy.jpg "finish and clothes" \
    --image art/concepts/armed-groups/lineup-v1-agy.jpg "coat and bowler"
```

The line-up is the branch's third image so that the coats match.
