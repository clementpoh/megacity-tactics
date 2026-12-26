//! The shortlist reads the roster after filing. It never grants credit.
use super::*;
use sim::soldiers::{Knack, Roster};

const PAGE: usize = 3;

struct Hint {
    knack: Knack,
    names: String,
}

// A whole squad can approach the same threshold together. Show the deed
// once, and keep even a full six-agent set of partnerships readable.
fn hints(roster: &Roster) -> Vec<Hint> {
    let mut groups = Vec::new();
    for k in Knack::ALL {
        let mut names = Vec::new();
        for (index, member) in roster.members().iter().enumerate() {
            let s = member.soldier;
            if k.shared() {
                for other in &roster.members()[index + 1..] {
                    let id = other.soldier.id;
                    if k == Knack::IOweYou {
                        if let Some((helper, patient)) = roster.owed_rescue(s.id, id) {
                            names.push(format!("{} helps {}", helper.name(), patient.name()));
                        }
                    } else if roster.joint_progress(s.id, id, k) + 1 == k.threshold() {
                        names.push(format!("{} + {}", s.id.name(), id.name()));
                    }
                }
            } else if s.knacks.one_away(k) {
                names.push(s.id.name());
            }
        }
        if !names.is_empty() {
            groups.push((k, names));
        }
    }
    // Give individual specialisms space before common squad-wide milestones.
    groups.sort_by_key(|(k, names)| (k.shared(), names.len()));
    groups
        .into_iter()
        .map(|(knack, names)| Hint {
            knack,
            names: names
                .chunks(if knack.shared() { 3 } else { 6 })
                .map(|chunk| chunk.join("   ·   "))
                .collect::<Vec<_>>()
                .join("\n"),
        })
        .collect()
}

pub(in crate::city) fn available(roster: &Roster) -> bool {
    !hints(roster).is_empty()
}

pub(in crate::city) fn pages(roster: &Roster) -> usize {
    hints(roster).len().div_ceil(PAGE).max(1)
}

impl Layout {
    pub(super) fn hint_link(&self, p: &mut ChildSpawnerCommands, roster: &Roster) {
        let list = hints(roster);
        let Some(first) = list.first() else { return };
        p.spawn(row(6.)).with_children(|p| {
            p.spawn(self.icons.icon(first.knack, 19., SEAL));
            self.button(p, Action::OneAway, "One away  ›");
            p.spawn(self.label(first.knack.name(), 13., SEAL, true));
        });
    }

    pub(in crate::city::hud) fn one_away(
        &self,
        commands: &mut Commands,
        roster: &Roster,
        page: usize,
    ) {
        let list = hints(roster);
        let pages = list.len().div_ceil(PAGE).max(1);
        self.sheet(commands, |p| {
            p.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..row(6.)
            })
            .with_children(|p| {
                self.button(p, Action::Roster, "‹  Roster");
                p.spawn(self.label("ONE AWAY", 19., GREEN, true));
                if pages > 1 {
                    self.button(p, Action::Previous, "‹");
                    p.spawn(self.label(format!("{} / {pages}", page + 1), 14., INK, true));
                    self.button(p, Action::Next, "›");
                }
            });
            p.spawn(self.label(
                "Complete the deed and return. Partners must both come back.",
                14.,
                INK,
                false,
            ));
            for hint in list.iter().skip(page * PAGE).take(PAGE) {
                let k = hint.knack;
                let kind = if k.shared() {
                    "Pair"
                } else if k.uncanny() {
                    "Uncanny"
                } else {
                    "Ordinary"
                };
                rule(p);
                p.spawn(row(12.)).with_children(|p| {
                    p.spawn(
                        self.icons
                            .icon(k, if self.small { 28. } else { 36. }, GREEN),
                    );
                    p.spawn(Node {
                        flex_grow: 1.,
                        flex_basis: px(0.),
                        min_width: px(0.),
                        ..column(2.)
                    })
                    .with_children(|p| {
                        p.spawn(self.label(
                            format!(
                                "{}   {}/{}   ·   {kind}",
                                k.name(),
                                k.threshold() - 1,
                                k.threshold()
                            ),
                            17.,
                            GREEN,
                            true,
                        ));
                        p.spawn(self.label(&hint.names, 15., SEAL, true));
                        p.spawn(self.label(format!("Next  ·  {}", deed(k)), 15., INK, true));
                        p.spawn(self.label(
                            format!("Reward  ·  {}", description(k).1),
                            14.,
                            GREEN,
                            false,
                        ));
                    });
                });
            }
        });
    }
}

pub(in crate::city) fn deed(knack: Knack) -> &'static str {
    match knack {
        Knack::Quickdraw => "Land a direct Quick hit.",
        Knack::Sentinel => "Land a direct hit on Guard.",
        Knack::Medic => "Stabilise a patient.",
        Knack::Usher => "Guide a civilian all the way to an exit.",
        Knack::Spotter => "Spot a new enemy a colleague damages by next round.",
        Knack::Deadeye => "Land a direct Aimed hit.",
        Knack::Anatomist => "Land an Aimed hit on an exposed working heat organ.",
        Knack::Breacher => "Detonate a breaching charge.",
        Knack::QuietHands => "Restrain a captive.",
        Knack::Knifework => "Land a knife hit.",
        Knack::Bouncer => "Shove an enemy.",
        Knack::Steady => "Land a direct hit while kneeling.",
        Knack::Bearer => "Carry a patient to safety.",
        Knack::Breakfall => "Survive being knocked over or down.",
        Knack::BorrowedEyes => "Return from a mission watched by a turned Window.",
        Knack::AfterYou => "Advance the objective after delaying.",
        Knack::Guardian => "Stabilise or lift a colleague in enemy sight.",
        Knack::Judo => "Shove an enemy into something or off a ledge.",
        Knack::LoadBearer => "Witness a collapse.",
        Knack::Discretion => "Win a case involving a horror with no witnesses.",
        Knack::Scrambler => "Make a deliberate drop.",
        Knack::PressLiaison => "End a turn beside a reporter. Win with the crew unharmed.",
        Knack::Catfoot => "Win an infiltration as the courier.",
        Knack::Slipstream => "Follow a teammate through a watched door by next round.",
        Knack::Sidestep => "Dodge a melee attack.",
        Knack::FiremansLift => "Carry a downed agent out.",
        Knack::Relay => "Deliver a carried civilian to safety.",
        Knack::SecondPairOfHands => "Stand beside a patient a colleague stabilises.",
        Knack::LastOneOut => "Extract last on a successful mission.",
        Knack::StayWithMe => "Stabilise a patient on their final bleeding turn.",
        Knack::Plumber => "Drain an active flood.",
        Knack::LiveWire => "Use a shutoff to isolate a live power line.",
        Knack::Doorman => "Close a door to break enemy sight of a colleague.",
        Knack::FurnitureMover => "Move cover once per mission.",
        Knack::Locksmith => "Use a keypad to open a locked route.",
        Knack::Improviser => "Use a control and complete the primary objective.",
        Knack::FamiliarFace => "Guide a civilian to an exit.",
        Knack::TrafficWarden => "Guide a civilian to an exit you haven’t used this mission.",
        Knack::SteadyVoice => "Guide a panicked civilian to safety.",
        Knack::FollowThrough => "Cause a collision with a shove.",
        Knack::Wrestler => "Restrain a captive.",
        Knack::Counterweight => "Survive forced movement.",
        Knack::Opportunist => "Land a flanking melee hit.",
        Knack::WaterReader => "Spot a Silt once per mission.",
        Knack::ColdReader => "See a Window turn or spot a turned one once per case.",
        Knack::HeatSense => "See a Stoker once per mission.",
        Knack::Matador => "Escape a marked haymaker or dodge a horror’s melee attack.",
        Knack::Undertow => "Strand a Silt or see it crawl on land once per case.",
        Knack::BadFeeling => "End a turn beside a visible horror once per mission.",
        Knack::DejaVu => "See a civilian become a witness once per mission.",
        Knack::Leapfrog => "Take a step while your partner is on Guard.",
        Knack::OldRoutine => "Return from a mission together.",
        Knack::IOweYou => "Stabilise each other, once in each direction.",
        Knack::DoubleAct => "Restrain a captive with your partner beside them.",
        Knack::WithoutAWord => "Win an infiltration together.",
    }
}

pub(super) fn description(knack: Knack) -> (&'static str, &'static str) {
    match knack {
        Knack::Catfoot => ("Courier runs", "No extra cost for doors or rubble."),
        Knack::Slipstream => (
            "Follow through watched doors",
            "Step behind a colleague for free.",
        ),
        Knack::Sidestep => ("Melee dodges", "Step aside for free after a miss."),
        Knack::FiremansLift => ("Agents carried out", "Step onto a patient and lift them."),
        Knack::Relay => ("Civilians carried out", "Pass a patient to a colleague."),
        Knack::SecondPairOfHands => ("Assisted saves", "Give 1 AP to a neighbour."),
        Knack::LastOneOut => ("Last to leave", "Take a downed colleague out beside you."),
        Knack::StayWithMe => ("Last-minute saves", "Pause bleeding beside you."),
        Knack::Plumber => ("Floods drained", "Seal a burst water main."),
        Knack::LiveWire => ("Power isolated", "Restore a circuit at a nearby fitting."),
        Knack::Doorman => ("Doors shut across sight", "Close the door behind you."),
        Knack::FurnitureMover => ("Cover moved", "Pull a cart and step back."),
        Knack::Locksmith => ("Routes unlocked", "Open a lock over two turns."),
        Knack::Improviser => ("Controls used on jobs", "Use a ruined control once."),
        Knack::FamiliarFace => ("Evacuations", "Have a frightened bystander follow you."),
        Knack::TrafficWarden => ("Exits used", "Choose which exit a civilian will use."),
        Knack::SteadyVoice => ("Panicked evacuees", "Calm nearby bystanders."),
        Knack::FollowThrough => ("Shove impacts", "Step into the vacated space."),
        Knack::Wrestler => ("Captives restrained", "Hold a foe in place until released."),
        Knack::Counterweight => ("Displacements", "Brace beside a wall against a push."),
        Knack::Opportunist => ("Flanking hits", "React when a foe steps out of reach."),
        Knack::WaterReader => ("Silt seen", "Read last round’s ripples."),
        Knack::ColdReader => (
            "Windows seen turning or turned",
            "See which known Windows will turn.",
        ),
        Knack::HeatSense => ("Stokers seen", "Trace a Stoker through its steam."),
        Knack::Matador => ("Horror attacks evaded", "Take a free step into an opening."),
        Knack::Undertow => (
            "Silt stranded or seen crawling on land",
            "See a route back to water.",
        ),
        Knack::BadFeeling => ("Close encounters", "Sense an unseen presence nearby."),
        Knack::DejaVu => ("Witness echoes", "Recognise traces of a past sighting."),
        Knack::Leapfrog => ("Steps under Guard", "Walk through your partner’s tile."),
        Knack::OldRoutine => ("Missions together", "Exchange turns before acting."),
        Knack::IOweYou => ("Mutual saves", "Opt in to step towards a fallen partner."),
        Knack::DoubleAct => ("Joint restraints", "Restrain a foe held by your partner."),
        Knack::WithoutAWord => ("Infiltrations won", "Have your partner work a control."),
        Knack::Quickdraw => ("Quick hits", "First Quick each turn costs 0.5 AP less."),
        Knack::Sentinel => ("Guard hits", "React twice on one Guard order."),
        Knack::Medic => ("Stabilisations", "Revive patients immediately at 1 HP."),
        Knack::Usher => ("Evacuations", "One order also directs nearby civilians."),
        Knack::Spotter => ("Spotting assists", "New contacts give allies +10% to hit."),
        Knack::Deadeye => ("Aimed hits", "Halve the cover penalty when aiming."),
        Knack::Anatomist => ("Aimed organ hits", "Standard disables exposed organs."),
        Knack::Breacher => ("Charges set off", "They spare anyone beside them."),
        Knack::QuietHands => ("Enemies restrained", "One baton hit fells the unaware."),
        Knack::Knifework => ("Knife hits", "The knife gets past armour."),
        Knack::Bouncer => ("Enemies shoved", "Your shove also leaves them prone."),
        Knack::Steady => ("Hits while kneeling", "Kneel and stand for 0 AP."),
        Knack::Bearer => ("People carried out", "Use your secondary while carrying."),
        Knack::Breakfall => (
            "Falls survived",
            "Land one storey lighter and keep your feet.",
        ),
        Knack::BorrowedEyes => (
            "Watched by a Window",
            "While one watches, glimpse its friends.",
        ),
        Knack::AfterYou => ("Delay, then advance the task", "Choose who you act after."),
        Knack::Guardian => ("Saves in enemy sight", "Swap places with a colleague."),
        Knack::Judo => ("Shoves into things", "Shove sideways as well."),
        Knack::LoadBearer => ("Collapses seen", "See what holds up each floor."),
        Knack::Discretion => ("Horrors nobody saw", "Send civilians into shelter."),
        Knack::Scrambler => ("Deliberate drops", "Climb up a floor without stairs."),
        Knack::PressLiaison => (
            "End turn by press, win with crew unhurt",
            "Lead the crew for a round.",
        ),
    }
}
