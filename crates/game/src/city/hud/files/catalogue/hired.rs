//! Pages about the gangs and private forces that factions hire (ADR 0053). Each arrives the
//! first time a team sees them. A page never says who paid, because only a captive can.
//! What the group itself has noticed arrives once one of them has talked. The prose has no
//! digits.
use super::{Account, Campaign, branded, said};
use sim::{
    battle::goods::ELBOW_ROOM,
    city::GOODS_FUNDS,
    crews::Crew,
    enemy_ai::{REACH, ROOM},
    grid::CHARGE_BLAST,
    scrutiny::BURST,
};

pub(super) fn name(crew: Crew) -> &'static str {
    match crew {
        Crew::Tallymen => "The Tallymen",
        Crew::Sumpers => "The Sumpers",
        Crew::Ferrymen => "The Ferrymen",
        Crew::QuietHours => "Quiet Hours",
        Crew::OldGarrison => "The Old Garrison",
    }
}

pub(super) fn text(crew: Crew) -> &'static str {
    match crew {
        Crew::Tallymen => {
            "Debt collectors in oxblood coats and black bowlers. They hire out as muscle and keep an eye open for anyone who owes. If the debtor is not in, they take somebody the debtor will pay for."
        }
        Crew::Sumpers => {
            "Water thieves from the old tunnels, in yellow oilskins and waders. They sell what they drain by the bucket. Whatever they were hired for, one of them goes to the pipes."
        }
        Crew::Ferrymen => {
            "Smugglers in straw hats who run the black market. They come for a crate and go home with it. Stay out of the way and they will not bother with you."
        }
        Crew::QuietHours => {
            "Private guards in indigo, for people who find a Pax shield on the door a little public. They stand where they are told, never give chase, and go home when the job costs more than it pays."
        }
        Crew::OldGarrison => {
            "Heirs of the soldiers the founders disbanded. They keep the crested helmets and the drill, and hire out by the day. If you are behind a wall, they do not go round it."
        }
    }
}

pub(super) fn accounts(crew: Crew) -> [Account; 2] {
    match crew {
        Crew::Tallymen => [
            said("Tallyman, on the step", "We always knock."),
            said(
                "Neighbour, Terrace ward",
                "Nobody knocked. The door was open and the kettle was still on.",
            ),
        ],
        Crew::Sumpers => [
            said(
                "Watershed Conservancy",
                "They steal from every household in the city.",
            ),
            said(
                "Tenant, Pump Street",
                "They charge half as much and carry it up the stairs.",
            ),
        ],
        Crew::Ferrymen => [
            said(
                "Ferryman",
                "Nobody loses by us. Things get where they are going.",
            ),
            said(
                "Panorama camera operator",
                "My camera went missing on a Monday. By Friday they had sold it back to me.",
            ),
        ],
        Crew::QuietHours => [
            said("Quiet Hours brochure", "You will not know we are there."),
            said(
                "Dorian Kessane, Pax Mutual",
                "At that price, I would check.",
            ),
        ],
        Crew::OldGarrison => [
            said(
                "Old Garrison sergeant",
                "The Senate sent us home. It never told us to stand down.",
            ),
            said(
                "Senate records clerk",
                "It did. The letter came back unopened.",
            ),
        ],
    }
}

/// What they have noticed for themselves, and explain badly.
pub(super) fn noticed(crew: Crew) -> Account {
    match crew {
        Crew::Tallymen => said(
            "Captured Tallyman",
            "Some of them come to the door smiling and pay in full. We have stopped calling there.",
        ),
        Crew::Sumpers => said(
            "Captured Sumper",
            "We leave the deepest pipes alone now. The water pulls back.",
        ),
        Crew::Ferrymen => said(
            "Captured Ferryman",
            "There is one sealed crate we have delivered four times. Nobody remembers collecting it.",
        ),
        Crew::QuietHours => said(
            "Captured guard",
            "One contract, up in a spire, has us stand facing the wall. We do not ask.",
        ),
        Crew::OldGarrison => said(
            "Captured soldier",
            "Our oath names a door to be held. Not one of us knows where it is.",
        ),
    }
}

pub(super) fn facts(crew: Crew, c: &Campaign) -> Vec<(&'static str, String)> {
    let not_ours = "Not on our bill".to_owned();
    match crew {
        Crew::Tallymen => vec![
            (
                "On a job",
                "One of them walks a bystander to an exit at half speed".into(),
            ),
            (
                "To stop it",
                "Put the collector down or off their feet, and the person runs".into(),
            ),
            (
                "Shooting them",
                "Never hits the person they hold. A blast does".into(),
            ),
        ],
        Crew::Sumpers => vec![
            (
                "On a job",
                "One of them breaks the water mains, a few blows at a time".into(),
            ),
            (
                "To stop it",
                "Get to them first, or shut the line off at its control".into(),
            ),
            (
                "What they break",
                format!("{not_ours}, but a burst main still adds {BURST} scrutiny"),
            ),
        ],
        Crew::Ferrymen => {
            let mut lines = vec![
                (
                    "On a job",
                    format!(
                        "They ignore anyone more than {ELBOW_ROOM} tiles away, unless attacked"
                    ),
                ),
                (
                    "Their crate",
                    format!(
                        "Worth {GOODS_FUNDS} funds if we bring it home. Take it and they come after it"
                    ),
                ),
                (
                    "For sale",
                    "Scarce guns and plate, when a maker will not sell to us".into(),
                ),
            ];
            if let Some(item) = c.restricted_goods() {
                lines.push(("This week", format!("One {}", branded(c, item))));
            }
            lines
        }
        Crew::QuietHours => vec![
            (
                "On a job",
                format!("They go for anyone within {REACH} tiles of their post"),
            ),
            (
                "Drawing them off",
                format!("They move {ROOM} tiles from it at most"),
            ),
            (
                "They walk out",
                "Once half of them are down. A baton counts as well as a bullet".into(),
            ),
        ],
        Crew::OldGarrison => vec![
            (
                "On a job",
                "One of them fixes a charge to whatever an agent is hiding behind".into(),
            ),
            (
                "Once it is set",
                "We always hear it. It goes off at the start of their next turn".into(),
            ),
            (
                "The blast",
                format!(
                    "{} damage to what it is on, {} to anyone beside it",
                    CHARGE_BLAST.source_damage, CHARGE_BLAST.unit_damage
                ),
            ),
            ("What they break", not_ours),
            (
                "Spoils",
                "Whoever carries the charge drops it when they die".into(),
            ),
        ],
    }
}
