# Evidence at headquarters

[Design guide](README.md) · [East Ward](playtests/east-ward.md) · [Standalone trials](campaign.md#standalone-playtests) · [Research](research.md)

**Agreed investigation principles, proposed paper exercise.** [ADR 0016](../decisions/0016-research-structure.md#amendment--bureau-investigations) records the direction from the [hospital exercise](political-missions.md#the-register-in-bureau-custody). The three standalone missions stop at the morning edition. They create no campaign evidence. This design explores a future campaign version of [East Ward](playtests/east-ward.md) using the [research web](narrative/story.md#research-structure). The names, clues, costs and times below are examples for testing.

## What does keeping the register buy me?

An independent investigation. The Bureau can check the entries privately, decide whose help it needs and limit what each party sees. In exchange it passes up the immediate field favour. A sealed original also gives the Bureau something it can no longer offer once it starts reading.

Show one file in **Headquarters → Evidence**. Its first line answers *where is the original, what condition is it in, and who else has access?* Below that, group findings by source, then list open questions and the next decisions. A return visit should show what changed since the last reading. Keep closed files searchable.

| At the end of the mission | What reaches the file |
| --- | --- |
| An agent left with the sealed register | Bureau holds the original. Staff can examine the sleeve. No one received the entries from the squad. |
| An agent transmitted, then left with the register | Bureau holds the opened original. Panorama has its own copy, even after suppression. |
| An agent returned it to Amarant | Amarant holds the original. The Bureau has a receipt and any independently recorded observations. |
| The register stayed behind, including after the carrier fell | No original. Retain any confirmed observations and record a prior transmission if one occurred. A copy held by Panorama gives the Bureau no right to retrieve it. |

Use the final custody outcome even on a failed rescue. A visit to reception can establish that two contractors signed in. It cannot tell staff what is inside the register. The Last Tram supplies testimony only if someone actually gives it. The Dry Ledger's two site visits do not, by themselves, award a physical document.

## Actions can follow one another

Default to **Preserve**. Let the player inspect, commission a study, share an extract and preserve the original in the same case. Before an irreversible step, show the change to custody, the audience, any cost and which options close. Cancelling leaves the file untouched.

| Action | What the player gets | Price or opportunity lost |
| --- | --- | --- |
| **Inspect** | Examine visible markings, then optionally authorise opening and reading. Run routine internal checks together whenever new facts make them possible. | No day or funds for ordinary checks. Breaking the seal permanently rules out a sealed handover. |
| **Research** | Ask a specific question, such as whether two entries could have the same author. Show the necessary source, method, likely limits and completion day. | For a first test, reserve one lab slot for two campaign days and spend 10 funds on acceptance. Another study waits. Ordinary handwriting work has no horror exposure. Preview exposure or damage separately if a different method carries either risk. |
| **Share** | Select a named recipient and preview the exact extract, copy or original. An extract can solicit a witness or a shift record without giving away every name. | The recipient keeps what they learn. Giving up the original ends physical examination. Block transfer while a study needs the original and explain when it will be free. |
| **Preserve** | Retain present custody and condition, including an opened seal. Leave the question available for later. | No automatic cost, time advance or research. Other incidents and any explicitly dated offer still progress when the player advances the campaign. |

Routine checks may find corroboration, a contradiction or no match. Attach the source and date to each result. A lead stays open until evidence answers it or the player sets it aside. New evidence can reopen it. Repeating a search on unchanged sources yields the existing result. A second copy of the same record provides no independent confirmation.

Keep **filing** and **sharing** separate. Filing determines the official account and settles the mission once. Sharing changes who knows specific facts or holds the item. Show any promised response and its conditions before sending. Redact unrelated patients by default. A private recipient may act on a lead, but a private extract does not automatically make the contents public. Neither re-sharing nor a later handover reopens a closed field reward.

## A possible first file

> **014-A · East Ward**
>
> Bureau safe · Original sealed · No copies issued
>
> The dates on the sleeve are 43 years apart. Reception records two contractors entering. Neither has been accounted for.
>
> **Open the sleeve?** Staff can check the names immediately. The register can never again be offered sealed.

Suppose the player kept the register, filed a selective account and chose **Inspect**.

1. Staff read entries for Elias Venn at 14:30, Mara Senn at 14:35 and Ivo Dast at 14:40. A note asks for return to Civic Continuity. The script resembles writing on much older pages.
2. Staff check civic records, compare the reception signatures if available and ask the Caretaker about the note. Show these results together. The inscription gives a lead on a records room. It neither pays for restoration nor unlocks the archive.
3. **Research** could compare the hands. Starting on day 4 would occupy the slot through days 4 and 5, with findings on day 6. A resemblance alone cannot establish the writer's identity or explain the dates.
4. In parallel, **Share** could send only Venn and Senn's entries to Caisson to check a shift roster. The preview shows the two names and times, hides Dast and warns that Caisson could confront Amarant. If Caisson confirms a 22:00 shift, the discrepancy is real. The workers' fate is still unknown.
5. **Preserve** keeps the opened original. The file now distinguishes the Bureau's observations, Caisson's response and any pending study. The player can return after the next incident.

## Continuity and playtest questions

A later implementation would record a stable case and item identity, custody changes, condition, sources, recipients and the facts each received. Record accepted orders and completion days in a versioned campaign journal. Rebuild the same file on reload without charging, notifying or paying twice. Older saves should start with no invented items. Standalone replays should remain isolated.

First test the same file sealed, opened privately and already leaked. Can players predict which names each faction knows? Is there a reason to delay opening? Would they give up two days of lab time for a qualified answer? Can they tell a missing source from a contradiction? Resolve those questions before setting costs or adding campaign rules.
