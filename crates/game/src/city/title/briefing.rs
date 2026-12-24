//! What a new director reads before the first case, on the way from New Campaign to the
//! tram stop. The words are the ones in `docs/design/introduction.md`, and a test holds
//! them together. That page has no spoilers, so nothing the story reveals belongs here.
use crate::{
    city::hud::{GREEN, RULE, SEAL, STOCK},
    portraits::Portraits,
    symbols::{Crest, Symbol, Symbols},
};
use bevy::prelude::*;
use sim::orchard::Party;

pub(super) const PAGES: usize = 3;
/// The sheet, on a window 720 high and at least 880 wide.
pub(super) const LEFT: f32 = 40.;
pub(super) const WIDTH: f32 = 640.;
pub(super) const TOP: f32 = 26.;
pub(super) const HEIGHT: f32 = 586.;

const INK: Color = Color::srgb(0.045, 0.115, 0.15);
const SOFT: Color = Color::srgb(0.27, 0.32, 0.32);

const TITLES: [&str; PAGES] = ["The city", "Your work", "Your first file"];

const CITY: [&str; 3] = [
    "Daymark stands under a dome that its people call the Canopy. Outside are the wastes. Inside, the city makes its own daylight, and has done well by it: garden terraces, trams, fountains, and airships arriving from the other domed enclaves to trade for its power.",
    "It is the year 200 After Founding. The bicentennial Founding Day is coming and civic optimism has never been higher.",
    "Each essential service belongs to somebody. Help or hurt a faction and you feel it the next time you need them.",
];

const FACTIONS: [(Crest, &str, &str); 9] = [
    (
        Crest::Senate,
        "The Senate of Daymark",
        "The government, and your funding. It is broke.",
    ),
    (
        Crest::Pax,
        "Pax Mutual",
        "Policing, sold by subscription tier",
    ),
    (Crest::Wellspring, "Wellspring Authority", "Power"),
    (
        Crest::Conservancy,
        "Watershed Conservancy",
        "Water, by the ration",
    ),
    (
        Crest::Caisson,
        "Caisson Syndicate",
        "The labour and maintenance crews of the undercity",
    ),
    (Crest::Amarant, "House Amarant", "Food and biotech"),
    (Crest::Panorama, "Panorama", "The news"),
    (
        Crest::Skyward,
        "Skyward",
        "A growing faith that looks to what lies beyond the dome",
    ),
    (
        Crest::Reserve,
        "Founders’ Reserve",
        "The bank that holds the Senate’s debt",
    ),
];

const BUREAU: &str = "You direct the Bureau of Civic Assurance, a new office with a handful of agents and an old headquarters in the undercity. Over the radio your teams are VIGIL.";

const STEPS: [(&str, &str); 5] = [
    (
        "Choose",
        "Incidents open around the city and wait only a couple of days. You often can’t answer them all, and the host of a case you miss remembers.",
    ),
    (
        "Deploy",
        "Take up to six agents into a building that belongs to one of the factions.",
    ),
    (
        "Fight, carefully",
        "Walls break, water mains flood and gas burns. Bystanders run, get hurt, and see things.",
    ),
    (
        "File",
        "Every wall you broke had an owner, and every witness has a story. Pay to keep it quiet, share it with someone who will owe you, or publish and let the city know.",
    ),
    (
        "Carry on",
        "Agents recover, improve, or are mourned. Spend what is left on new hires, better gear, research and restoring the office.",
    ),
];

const LEDGERS: [(Symbol, &str); 4] = [
    (Symbol::Funds, "Funding pays for everything."),
    (
        Symbol::Standing,
        "Standing with each faction decides who asks for your help and who resents you turning up.",
    ),
    (Symbol::Secrecy, "Secrecy is how little the public knows."),
    (
        Symbol::Spread,
        "Spread is how far the trouble has reached in each district.",
    ),
];

const CASE: [&str; 3] = [
    "Your first file looks routine. Five members of an inspection crew went to work one morning and never came home. The access log says that they all left on time.",
    "Every mission is a political act. Where you fight, what you break and who sees it matter as much as winning.",
    "The city is worth saving. It is bright, working and hopeful, so there is something to lose.",
];

pub(super) struct Sheet<'a> {
    pub scale: f32,
    pub regular: &'a Handle<Font>,
    pub bold: &'a Handle<Font>,
    pub symbols: &'a Symbols,
    pub portraits: &'a Portraits,
}

impl Sheet<'_> {
    fn text(&self, words: impl Into<String>, size: f32, color: Color, bold: bool) -> impl Bundle {
        let font = if bold { self.bold } else { self.regular };
        (
            Text::new(words),
            TextFont::from_font_size(size * self.scale).with_font(font.clone()),
            TextColor(color),
        )
    }

    fn row(&self, gap: f32) -> Node {
        Node {
            align_items: AlignItems::Center,
            column_gap: px(gap * self.scale),
            ..default()
        }
    }

    fn column(&self, gap: f32) -> Node {
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(gap * self.scale),
            ..default()
        }
    }

    /// A grid whose columns share the width, however long the words in one are.
    fn grid(&self, columns: u16, row_gap: f32) -> Node {
        Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(columns, 1.),
            column_gap: px(16. * self.scale),
            row_gap: px(row_gap * self.scale),
            ..default()
        }
    }

    fn rule(&self, p: &mut ChildSpawnerCommands) {
        p.spawn((
            Node {
                height: px(1),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(RULE),
        ));
    }

    pub fn draw(&self, p: &mut ChildSpawnerCommands, page: usize) {
        let s = self.scale;
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(LEFT * s),
                top: px(TOP * s),
                width: px(WIDTH * s),
                height: px(HEIGHT * s),
                padding: UiRect::axes(px(30. * s), px(22. * s)),
                border_radius: BorderRadius::all(px(4. * s)),
                ..self.column(11.)
            },
            BackgroundColor(STOCK),
        ))
        .with_children(|p| {
            p.spawn(self.row(10.)).with_children(|p| {
                p.spawn(self.symbols.crest(Crest::Bureau, 34. * s));
                p.spawn((
                    Node {
                        flex_grow: 1.,
                        ..default()
                    },
                    self.text("BUREAU OF CIVIC ASSURANCE", 13., GREEN, true),
                ));
                p.spawn(self.text(
                    format!("BRIEFING  {} OF {PAGES}", page + 1),
                    13.,
                    SEAL,
                    true,
                ));
            });
            self.rule(p);
            p.spawn(self.text(TITLES[page], 30., INK, true));
            match page {
                0 => self.city(p),
                1 => self.work(p),
                _ => self.case(p),
            }
        });
    }

    fn city(&self, p: &mut ChildSpawnerCommands) {
        for words in CITY {
            p.spawn(self.text(words, 16., INK, false));
        }
        self.rule(p);
        p.spawn(self.grid(3, 9.)).with_children(|p| {
            for (crest, name, runs) in FACTIONS {
                p.spawn(Node {
                    align_items: AlignItems::FlexStart,
                    ..self.row(8.)
                })
                .with_children(|p| {
                    p.spawn(self.symbols.crest(crest, 34. * self.scale));
                    p.spawn(self.words()).with_children(|p| {
                        p.spawn(self.text(name, 13.5, INK, true));
                        p.spawn(self.text(runs, 13., SOFT, false));
                    });
                });
            }
        });
    }

    fn work(&self, p: &mut ChildSpawnerCommands) {
        p.spawn(self.text(BUREAU, 16., INK, false));
        self.rule(p);
        p.spawn(self.column(8.)).with_children(|p| {
            for (step, words) in STEPS {
                p.spawn(Node {
                    align_items: AlignItems::FlexStart,
                    ..self.row(12.)
                })
                .with_children(|p| {
                    p.spawn((
                        Node {
                            width: px(118. * self.scale),
                            flex_shrink: 0.,
                            ..default()
                        },
                        self.text(step, 15., GREEN, true),
                    ));
                    p.spawn(self.words()).with_children(|p| {
                        p.spawn(self.text(words, 15., INK, false));
                    });
                });
            }
        });
        self.rule(p);
        p.spawn(self.grid(2, 10.)).with_children(|p| {
            for (symbol, words) in LEDGERS {
                p.spawn(self.row(10.)).with_children(|p| {
                    p.spawn(self.symbols.symbol(symbol, 26. * self.scale, GREEN));
                    p.spawn(self.words()).with_children(|p| {
                        p.spawn(self.text(words, 14., INK, false));
                    });
                });
            }
        });
    }

    fn case(&self, p: &mut ChildSpawnerCommands) {
        let [file, politics, city] = CASE;
        p.spawn(self.text(file, 19., INK, false));
        self.rule(p);
        for words in [politics, city] {
            p.spawn(self.text(words, 17., INK, false));
        }
        self.rule(p);
        // Say whose faces these are: the file above is about five missing people.
        p.spawn(self.text("YOUR TEAM", 13., GREEN, true));
        p.spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..self.row(0.)
        })
        .with_children(|p| {
            for (seat, badge) in (1..).zip(Party::Four.seats(false).into_iter().flatten()) {
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    ..self.column(6.)
                })
                .with_children(|p| {
                    p.spawn(self.portraits.standalone(seat, true, 88. * self.scale));
                    p.spawn(self.text(badge.given_name(), 15., INK, true));
                });
            }
        });
    }

    /// Text beside a picture. It wraps inside what the picture leaves.
    fn words(&self) -> Node {
        Node {
            flex_grow: 1.,
            flex_basis: px(0),
            min_width: px(0),
            ..self.column(1.)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_briefing_uses_the_words_of_the_written_introduction() {
        let page = include_str!("../../../../../docs/design/introduction.md").replace("**", "");
        let find = |words: &str| {
            let words = words.replace('’', "'");
            assert!(page.contains(&words), "not in introduction.md: {words}");
        };
        CITY.into_iter().chain(CASE).for_each(find);
        find(BUREAU);
        for (_, name, runs) in FACTIONS {
            find(&format!("| {name} | {runs} |"));
        }
        for (step, words) in STEPS {
            find(&format!(". {step}. "));
            find(words);
        }
        for (_, words) in LEDGERS {
            find(&format!("- {words}"));
        }
    }
}
