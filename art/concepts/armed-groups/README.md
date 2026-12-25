# Gangs and private forces

[Concept art](../README.md) · [The groups](../../../docs/design/armed-groups.md)

**Not yet generated.** Clement agreed to these on 2026-12-25. The clothes, hats and patches in the game are Claude's designs and were never painted, so the line-up comes first: it decides whether they are worth more detail before anyone polishes the models.

| Study | What it must settle |
| --- | --- |
| [Line-up](lineup.txt) | Whether the five look like they live in this city, and whether each one reads in grey and from above. Compare it with the [current models](models-v1-local.jpg) |
| [Evenhand branch](evenhand-branch.txt) | Whether the lender looks kind first and wrong second. The coats on the hooks must be findable, not obvious |

Run them from the repository root, the line-up first:

```sh
python3 scripts/agy_image.py art/concepts/armed-groups/lineup.txt art/concepts/armed-groups/lineup-v1-agy.jpg \
    --image art/concepts/armed-groups/models-v1-local.jpg "current game models" \
    --image art/concepts/morning-shift/faction-staff-v1-agy.jpg "proportions and finish"
python3 scripts/agy_image.py art/concepts/armed-groups/evenhand-branch.txt art/concepts/armed-groups/evenhand-branch-v1-agy.jpg \
    --image art/concepts/pump-street/morning-v1-agy.jpg "street" \
    --image art/concepts/morning-shift/residents-v1-agy.jpg "finish and clothes"
```

Once a line-up is picked, pass it to the branch as a third image so that the coats match.
