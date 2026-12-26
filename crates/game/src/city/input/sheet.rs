//! The equipment sheet and the saved kits beside its slots.
use super::*;
use sim::equipment::{Item, Loadout};

impl Input<'_, '_> {
    /// Open the sheet from the squad review or a personnel file.
    pub(super) fn open_sheet(&mut self, click: Option<Action>) -> bool {
        let members = self.city.campaign.roster().members();
        let agent = match (self.selection.screen, self.selection.office) {
            (Screen::Squad(_), _) => {
                let first = self.selection.squad.first().copied();
                first.or_else(|| members.first().map(|m| m.soldier.id))
            }
            (Screen::Office, OfficePage::Person(id)) => Some(id),
            _ => None,
        };
        let asked = self.pressed(Bind::Equipment) || matches!(click, Some(Action::Loadout(_)));
        if agent.is_none() || !asked {
            return false;
        }
        // An applicant has a personnel file but no equipment yet.
        self.selection.loadout = agent.filter(|&id| members.iter().any(|m| m.soldier.id == id));
        self.selection.rack = Rack::default();
        self.selection.kits = None;
        self.city.refusal = None;
        true
    }

    pub(super) fn sheet(&mut self, click: Option<Action>, id: SoldierId) {
        let Rack { slot, card } = self.selection.rack;
        let members = self.city.campaign.roster().members();
        let Some(at) = members.iter().position(|m| m.soldier.id == id) else {
            self.selection.loadout = None;
            return;
        };
        let worn = members[at].loadout;
        if self.saved_kits(click, id, worn) {
            return;
        }
        let previous = self.pressed(Bind::Previous);
        let next = self.pressed(Bind::Next);
        let up = self.pressed(Bind::Above);
        let down = self.pressed(Bind::Below);
        let back = self.keys.just_pressed(BACK);
        let item = match click {
            Some(Action::Equip(item)) => Some(item),
            _ => card.filter(|_| self.confirm()),
        };
        let buy = match (click, card) {
            (Some(Action::Buy(item) | Action::Smuggle(item)), _) => Some(item),
            (_, Some(item)) if self.pressed(Bind::Buy) => Some(item),
            _ => None,
        };
        if (back && card.is_some()) || click == Some(Action::Slots) {
            self.selection.rack.card = None;
            self.city.refusal = None;
        } else if self.back(click) || self.pressed(Bind::Equipment) {
            self.selection.loadout = None;
            self.city.refusal = None;
        } else if let Some(Action::Slot(slot)) = click {
            let card = worn.item(slot);
            self.selection.rack = Rack::open(slot, card);
            self.city.refusal = None;
            self.city.look_at(card);
        } else if matches!(click, Some(Action::Previous | Action::Next))
            || (card.is_none() && (previous || next))
        {
            // The arrows change agent until a slot is open. Then they move along its cards.
            let members = self.city.campaign.roster().members();
            let at = step(
                at,
                members.len(),
                !previous && click != Some(Action::Previous),
            );
            self.selection.loadout = Some(members[at].soldier.id);
            self.selection.rack.card = None;
            self.city.refusal = None;
        } else if let Some(item) = buy {
            // One key for whoever is selling. The card says who that is.
            if hud::from_ferrymen(&self.city.campaign, item) {
                self.order(|c| c.smuggle(item), |slot, _| slot.smuggle(item));
            } else {
                self.order(|c| c.buy(item), |slot, _| slot.buy(item));
            }
        } else if let Some(item) = item {
            self.equip(id, worn, item);
        } else if let Some(card) = card {
            let moves = [previous, next, up, down];
            if let Some(card) = hud::step(&self.city.campaign, card, moves) {
                self.selection.rack.card = Some(card);
                self.city.refusal = None;
                self.city.look_at(card);
            }
        } else if self.confirm() {
            let card = worn.item(slot);
            self.selection.rack.card = Some(card);
            self.city.look_at(card);
        } else if up || down {
            let order = hud::SLOT_ORDER;
            let at = order.iter().position(|&s| s == slot).unwrap_or_default();
            self.selection.rack.slot = order[step(at, order.len(), !up)];
        }
    }

    fn equip(&mut self, id: SoldierId, worn: Loadout, item: Item) {
        self.selection.rack = Rack::open(item.slot(), item);
        self.city.look_at(item);
        if worn.carries(item) {
            self.city.refusal = None;
        } else {
            self.order(|c| c.equip(id, item), |slot, _| slot.equip(id, item));
        }
    }

    /// Work the list of saved kits, or open it. False leaves the key or click to the sheet.
    fn saved_kits(&mut self, click: Option<Action>, id: SoldierId, worn: Loadout) -> bool {
        let Some(mut desk) = self.selection.kits.clone() else {
            if !(self.pressed(Bind::Kits) || click == Some(Action::Kits)) {
                return false;
            }
            let carried = self.city.kits.iter().position(|kit| kit.loadout == worn);
            self.selection.kits = Some(hud::Desk {
                at: carried.unwrap_or_default(),
                ..default()
            });
            self.selection.rack.card = None;
            self.city.refusal = None;
            return true;
        };
        let count = self.city.kits.len();
        let confirm = self.confirm();
        let kit = match click {
            Some(Action::Kit(at)) => Some(at),
            None if confirm && desk.at < count => Some(desk.at),
            _ => None,
        };
        let kit = kit.and_then(|at| Some((at, self.city.kits.get(at)?.loadout)));
        let up = self.pressed(Bind::Above);
        let (mut open, mut spent) = (true, true);
        if click == Some(Action::SaveKit) {
            self.city.save_kit(&mut desk, id);
        } else if self.keys.just_pressed(BACK)
            || self.pressed(Bind::Kits)
            || click == Some(Action::Slots)
        {
            // Esc leaves the name first, then the kits.
            open = desk.naming.take().is_some();
            self.city.refusal = None;
        } else if let Some((at, loadout)) = kit {
            desk.select(at);
            self.order(
                |c| hud::give(c, id, loadout),
                |slot, given| {
                    for item in given.orders {
                        slot.equip(id, item);
                    }
                },
            );
        } else if confirm || click == Some(Action::NameKit) {
            desk.select(count);
            desk.naming = Some(String::new());
        } else if desk.at < count && (self.pressed(Bind::DropKit) || click == Some(Action::DropKit))
        {
            if desk.doomed {
                self.city.kits.remove(desk.at);
                desk.select(desk.at);
            } else {
                desk.doomed = true;
            }
        } else if up || self.pressed(Bind::Below) {
            desk.select(step(desk.at, count + 1, !up));
        } else {
            // The rest of the sheet still works: its slots, its agents and the way out.
            spent = false;
            open = !matches!(click, Some(Action::Slot(_)));
            if click.is_some() || self.turn(None).is_some() {
                desk.select(desk.at);
            }
        }
        // Writing the same desk back would redraw the whole sheet every frame.
        let desk = open.then_some(desk);
        if self.selection.kits != desk {
            self.selection.kits = desk;
        }
        spent
    }
}
