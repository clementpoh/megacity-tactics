//! A single page of live offers. Recalculate the page after an order removes a row.
use super::*;
use sim::city::charter::Offer;

fn wrap(gap: f32) -> Node {
    Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: px(4.),
        ..row(gap)
    }
}

impl Layout {
    fn charter_row(&self, p: &mut ChildSpawnerCommands, offer: &Offer) {
        rule(p);
        p.spawn(wrap(8.)).with_children(|p| {
            let title = if offer.price > 0 {
                format!("{} · {}", offer.title, offer.price)
            } else {
                offer.title.clone()
            };
            if let Some(reason) = &offer.blocked {
                p.spawn(self.label(title, 16., SEAL, true));
                p.spawn(self.label(reason.clone(), 14., CORAL, false));
            } else {
                self.button(p, Action::CharterOrder(offer.key, offer.subject), title);
            }
        });
        p.spawn(self.label(offer.note.clone(), 15., INK, false));
    }

    fn charter_tabs(&self, p: &mut ChildSpawnerCommands, tab: u8) {
        const TABS: [&str; 7] = [
            "Operations",
            "Careers",
            "Studies",
            "Workshop",
            "Districts",
            "Support",
            "Cases",
        ];
        p.spawn(wrap(5.)).with_children(|p| {
            for (i, name) in (0u8..).zip(TABS) {
                if tab == i {
                    p.spawn(self.label(name, 17., GREEN, true));
                } else {
                    self.button(p, Action::Charter(i, 0), name);
                }
            }
        });
        if tab == 0 {
            p.spawn(wrap(6.)).with_children(|p| {
                p.spawn(self.label("Run until news", 14., SEAL, true));
                for speed in [1, 4, 12] {
                    self.button(p, Action::Speed(speed), format!("×{speed}"));
                }
            });
        }
    }

    pub(in crate::city::hud) fn charter(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        tab: u8,
        page: usize,
    ) {
        self.wide_sheet(commands, 840., |p| self.charter_body(p, city, tab, page));
    }

    fn charter_body(&self, p: &mut ChildSpawnerCommands, city: &CityLayer, tab: u8, page: usize) {
        let c = &city.campaign;
        p.spawn(wrap(9.)).with_children(|p| {
            let title = format!(
                "Act {}    ·    Day {}    ·    {} funds",
                c.act(),
                c.day(),
                c.funding()
            );
            p.spawn(self.label(title, 18., GREEN, true));
            if c.ending().is_none() {
                self.control(p, Action::Office, "City", None);
                self.button(p, Action::CaseBoard, "Board");
                self.control(p, Action::Wait, "Wait a day", None);
            }
        });
        rule(p);
        if let Some(end) = c.ending() {
            p.spawn(self.label("FINAL REPORT", 22., GOLD, true));
            if let Some(name) = c.final_sighting() {
                let line = format!("06:42   Two taps. The lift opens. {name} holds the door.");
                p.spawn(self.label(line, 17., SEAL, false));
            }
            p.spawn(self.label(end.account(), 21., INK, false));
            let stats = format!(
                "Secrecy {} · {} agents lost · {} findings",
                c.secrecy(),
                c.roster().losses(),
                c.findings().count()
            );
            p.spawn(self.label(stats, 16., GREEN, true));
            return;
        }
        if c.signed() {
            self.charter_tabs(p, tab);
            p.spawn(self.label(c.charter_notice(), 15., SEAL, false));
            p.spawn(self.label(c.charter_status(tab), 16., INK, false));
        } else {
            p.spawn(self.label("The Bureau’s second mandate", 24., INK, true));
            let invitation = concat!(
                "Trace the source through three case boards. Hold Station Zero and decide who keeps the lights on. ",
                "The charter adds field exposure, supply costs and lasting damage. ",
                "Ordinary cases keep their deadlines when you take a special assignment."
            );
            p.spawn(self.label(invitation, 18., SEAL, false));
        }
        if city.refusal.is_some() {
            let warning = "Order refused. Check the office ledger, captives and available squad.";
            p.spawn(self.label(warning, 15., CORAL, true));
        }
        if let Some((id, title)) = c.expedition()
            && let Some(d) = c.districts().iter().find(|d| d.id == id)
        {
            let reserved = format!(
                "Reserved today · {title} · Dispatch from {} or stand down.",
                d.name
            );
            p.spawn(self.label(reserved, 15., CORAL, true));
        }
        let offers = c.charter_offers(tab);
        let pages = offers.len().div_ceil(4).max(1);
        let page = page.min(pages - 1);
        for offer in offers.iter().skip(page * 4).take(4) {
            self.charter_row(p, offer);
        }
        if pages > 1 {
            p.spawn(row(9.)).with_children(|p| {
                self.button(p, Action::Previous, "Previous");
                p.spawn(self.label(format!("{} / {pages}", page + 1), 16., SEAL, true));
                self.button(p, Action::Next, "Next");
            });
        }
    }
}
