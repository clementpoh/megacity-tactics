//! The field report and the service list share dispatch order, even after
//! extraction. Identity, progress and assistance always follow the service ID.
use super::{Assistance, Detail, MissionReport, ResultsPanel};
use crate::{
    battle_view::icons::Icon,
    knack_icons::KnackIcons,
    portraits::Portraits,
    symbols::{Mark, Ribbon, Symbol, Symbols},
};
use bevy::prelude::*;
use sim::{
    battle::withdrawal::Fate,
    soldiers::{Knack, Knacks, PROFICIENCY_CAP, RECOVERY_DAYS, Service, SoldierId},
};

const MINT: Color = Color::srgb(0.43, 0.94, 0.78);
const GOLD: Color = Color::srgb(1., 0.79, 0.39);
const CORAL: Color = Color::srgb(1., 0.57, 0.49);
const WHITE: Color = Color::srgb(0.98, 0.99, 0.95);
const MUTED: Color = Color::srgb(0.74, 0.84, 0.86);

enum Face {
    File(SoldierId),
    Seat(u16, bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Progress {
    Partial,
    OneAway,
    Earned,
}

pub(super) struct Entry {
    face: Face,
    name: String,
    status: String,
    color: Color,
    gains: Vec<(Mark, String)>,
    knacks: Vec<(Knack, String, Progress)>,
    deeds: Vec<(Mark, String)>,
    ribbons: Vec<Ribbon>,
}

pub(super) fn knack_gains(before: Knacks, after: Knacks) -> Vec<(Knack, String, Progress)> {
    Knack::ALL
        .into_iter()
        .filter(|&k| after.count(k) > before.count(k))
        .map(|k| {
            let progress = if after.has(k) {
                Progress::Earned
            } else if after.one_away(k) {
                Progress::OneAway
            } else {
                Progress::Partial
            };
            let label = match progress {
                Progress::Earned => format!("{} earned", k.name()),
                Progress::OneAway => format!(
                    "{} {}/{} · One away",
                    k.name(),
                    after.count(k),
                    k.threshold()
                ),
                Progress::Partial => format!("{} {}/{}", k.name(), after.count(k), k.threshold()),
            };
            (k, label, progress)
        })
        .collect()
}

impl Entry {
    fn new(face: Face, name: String, fate: Option<Fate>, wounded: bool) -> Self {
        let (status, color) = match fate {
            Some(Fate::Missing) => ("Missing".into(), GOLD),
            Some(Fate::Dead) => ("Dead".into(), CORAL),
            _ => {
                let route = match fate {
                    Some(Fate::Extracted) => "Extracted",
                    Some(Fate::Recovered) => "Recovered",
                    _ => "Returned",
                };
                if wounded {
                    (format!("{route}  ·  {RECOVERY_DAYS} days to recover"), GOLD)
                } else {
                    (route.into(), MINT)
                }
            }
        };
        Self {
            face,
            name,
            status,
            color,
            gains: vec![],
            knacks: vec![],
            deeds: vec![],
            ribbons: vec![],
        }
    }

    fn service(service: Service, fate: Option<Fate>) -> Self {
        let before = service.before();
        let mut row = Self::new(
            Face::File(before.id),
            before.id.name(),
            fate,
            service.wounded(),
        );
        if service.after().is_none() && fate.is_none() {
            row.status = "Lost".into();
            row.color = CORAL;
        }
        if let Some(after) = service.after() {
            let old = before.proficiency;
            let new = after.proficiency;
            for (symbol, from, to) in [
                (Symbol::Aim, before.aim, after.aim),
                (Symbol::Reflex, before.reflex, after.reflex),
                (Symbol::Toughness, before.toughness, after.toughness),
            ] {
                if to > from {
                    let gain = format!("{symbol:?} +{}", to - from);
                    row.gains.push((Mark::Symbol(symbol), gain));
                }
            }
            for (order, from, to) in [
                (Icon::Quick, old.quick, new.quick),
                (Icon::Aimed, old.aimed, new.aimed),
                (Icon::Guard, old.guard, new.guard),
            ] {
                if to > from {
                    let gain = format!("{order:?} +{} ({to}/{PROFICIENCY_CAP})", to - from);
                    row.gains.push((Mark::Order(order), gain));
                }
            }
            if before.endurance != after.endurance
                && let Some((name, n, goal)) = before.endurance.training()
            {
                let gain = if after.endurance.cap() > before.endurance.cap() {
                    format!("{name} · {} AP max", after.endurance.cap())
                } else if after.endurance.recovery() > before.endurance.recovery() {
                    format!("{name} · +{} AP/turn", after.endurance.recovery())
                } else {
                    format!("{name} {}/{goal}", n + 1)
                };
                row.gains.push((Mark::Symbol(Symbol::Reflex), gain));
            }
            row.knacks = knack_gains(before.knacks, after.knacks);
        }
        row
    }

    pub(super) fn lines(self) -> Vec<String> {
        let mut lines = vec![format!("{} · {}", self.name, self.status)];
        if !self.gains.is_empty() {
            let gains: Vec<_> = self.gains.into_iter().map(|(_, text)| text).collect();
            lines.push(gains.join("   /   "));
        }
        lines.extend(self.knacks.into_iter().map(|(_, text, _)| text));
        lines.extend(self.deeds.into_iter().map(|(_, text)| text));
        lines
    }
}

pub(super) fn entries(report: &MissionReport, contact: Option<sim::city::Contact>) -> Vec<Entry> {
    let field = report.field.as_ref();
    let mut rows = Vec::new();
    for (i, &service) in report.soldiers.iter().enumerate() {
        let id = service.before().id;
        let mut row = Entry::service(service, field.and_then(|f| f.agents.get(i)).map(|a| a.1));
        for action in &report.assistance {
            match *action {
                Assistance::Stabilised { helper, patient } if helper == id => {
                    let deed = format!("{} stabilised {}", id.name(), patient.name());
                    row.deeds.push((Mark::Order(Icon::Stabilise), deed));
                }
                Assistance::EvacuatedStaff { helper } if helper == id => {
                    let person =
                        contact.map_or_else(|| "the staff member".to_string(), |c| c.name());
                    let deed = format!("{} directed {person} to safety", id.name());
                    row.deeds.push((Mark::Order(Icon::DirectCivilians), deed));
                }
                _ => {}
            }
        }
        rows.push(row);
    }
    if let Some(f) = field {
        if report.soldiers.is_empty() {
            for &(seat, fate) in &f.agents {
                rows.push(Entry::new(
                    Face::Seat(seat.0, f.search.is_some()),
                    crate::battle_view::seat_name(seat, f.search),
                    Some(fate),
                    false,
                ));
            }
        }
        if let Some((id, fate)) = f.survivor {
            rows.push(Entry::new(
                Face::File(id),
                format!("Search  ·  {}", id.name()),
                Some(fate),
                true,
            ));
        }
    }
    rows
}

/// Filing choices change the political settlement but share a service record.
/// Use the same settlement path as the filing desk without committing the attempt.
pub(super) fn preview_ribbons(
    rows: &mut [Entry],
    campaign: &sim::city::Campaign,
    report: &MissionReport,
) {
    let mut filed = campaign.clone();
    if filed.debrief(report).is_err() {
        return;
    }
    for row in rows {
        if let Face::File(id) = row.face {
            for k in Knack::PAIRS {
                let mut names = Vec::new();
                let mut close = Vec::new();
                for other in report
                    .soldiers
                    .iter()
                    .filter_map(|s| s.after())
                    .map(|s| s.id)
                    .filter(|&p| p != id)
                {
                    let before = campaign.roster().joint_progress(id, other, k);
                    let after = filed.roster().joint_progress(id, other, k);
                    if after == k.threshold() && before < after {
                        names.push(other.name());
                    } else if after + 1 == k.threshold() && before < after {
                        close.push(other.name());
                    }
                }
                if !names.is_empty() {
                    row.knacks.push((
                        k,
                        format!("{} with {}", k.name(), names.join(", ")),
                        Progress::Earned,
                    ));
                }
                if !close.is_empty() {
                    row.knacks.push((
                        k,
                        format!("{} with {} · One away", k.name(), close.join(", ")),
                        Progress::OneAway,
                    ));
                }
            }
            let previous = campaign.commendations(id).len();
            row.ribbons = filed
                .commendations(id)
                .into_iter()
                .skip(previous)
                .map(|award| Ribbon::from(award.distinction))
                .collect();
        }
    }
}

pub(super) struct Sheet<'a> {
    pub portraits: &'a Portraits,
    pub icons: &'a KnackIcons,
    pub symbols: &'a Symbols,
    /// The contract, or the creature that replaced it.
    pub contract: Option<Symbol>,
    pub bold: Handle<Font>,
    pub regular: Handle<Font>,
    pub size: Vec2,
    pub reserved: f32,
}

impl Sheet<'_> {
    fn label(&self, text: impl Into<String>, size: f32, color: Color, bold: bool) -> impl Bundle {
        let font = if bold { &self.bold } else { &self.regular };
        (
            Text::new(text),
            TextFont::from_font_size(size).with_font(font.clone()),
            TextColor(color),
        )
    }

    pub fn draw(
        &self,
        commands: &mut Commands,
        lines: Vec<String>,
        details: Vec<Detail>,
        rows: Vec<Entry>,
    ) {
        let width = (self.size.x - 24.).min(1160.);
        let compact = self.size.y < 780. || width < 960.;
        let stacked = width < 710.;
        let font = if compact { 13. } else { 15. };
        let face = if self.size.y < 625. {
            34.
        } else if compact {
            44.
        } else {
            54.
        };
        commands
            .spawn((
                ResultsPanel,
                GlobalZIndex(9),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(12),
                    left: px((self.size.x - width) * 0.5),
                    width: px(width),
                    max_height: px((self.size.y - self.reserved).max(100.)),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::top(px(3)),
                    ..default()
                },
                BorderColor::all(MINT),
                BackgroundColor(Color::srgba(0.035, 0.095, 0.125, 0.97)),
            ))
            .with_children(|p| {
                p.spawn((
                    ReportBody,
                    ScrollPosition::default(),
                    Node {
                        min_height: px(0),
                        overflow: Overflow::scroll_y(),
                        flex_direction: if stacked {
                            FlexDirection::Column
                        } else {
                            FlexDirection::Row
                        },
                        align_items: AlignItems::FlexStart,
                        padding: UiRect::all(px(12)),
                        column_gap: px(16),
                        row_gap: px(12),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    let column = |share| Node {
                        width: if stacked {
                            percent(100)
                        } else {
                            px((width - 40.) * share)
                        },
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.,
                        row_gap: px(4),
                        ..default()
                    };
                    p.spawn(column(0.46)).with_children(|p| {
                        let contract = self.contract.map(Mark::Symbol);
                        self.marked(p, contract, 0., &lines[0], font + 2., MINT, true);
                        for line in lines[1..].iter().filter(|s| !s.is_empty()) {
                            p.spawn(self.label(line, font + 1., WHITE, true));
                        }
                        for section in details.split(|d| d.text.is_empty()) {
                            let [title, figures @ ..] = section else {
                                continue;
                            };
                            self.marked(p, title.mark, 0., &title.text, font, GOLD, true);
                            p.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: px(1),
                                ..default()
                            })
                            .with_children(|p| {
                                // Unmarked figures line up with the marked ones.
                                let gutter = font + 9.;
                                for d in figures {
                                    let text = d.text.trim_start();
                                    self.marked(p, d.mark, gutter, text, font, MUTED, false);
                                }
                            });
                        }
                    });
                    p.spawn(column(0.54)).with_children(|p| {
                        p.spawn(self.label("FIELD TEAM", font + 2., MINT, true));
                        for row in rows {
                            self.card(p, row, compact, font, face);
                        }
                    });
                });
                p.spawn((
                    ScrollThumb,
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(3),
                        width: px(3),
                        ..default()
                    },
                    BackgroundColor(MINT),
                ));
            });
    }

    /// A line of text after its picture. `gutter` is the least room kept for the picture.
    #[allow(clippy::too_many_arguments)]
    fn marked(
        &self,
        p: &mut ChildSpawnerCommands,
        mark: Option<Mark>,
        gutter: f32,
        text: &str,
        size: f32,
        color: Color,
        bold: bool,
    ) {
        p.spawn(Node {
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|p| {
            if mark.is_some() || gutter > 0. {
                p.spawn(Node {
                    min_width: px(gutter),
                    padding: UiRect::right(px(6)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|p| {
                    if let Some(mark) = mark {
                        self.symbols.mark(p, mark, size + 3., color);
                    }
                });
            }
            p.spawn(self.label(text, size, color, bold));
        });
    }

    fn card(&self, p: &mut ChildSpawnerCommands, row: Entry, compact: bool, font: f32, face: f32) {
        p.spawn((
            Node {
                padding: UiRect::all(px(if compact { 5 } else { 7 })),
                align_items: AlignItems::Center,
                column_gap: px(10),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.075, 0.16, 0.19)),
        ))
        .with_children(|p| {
            match row.face {
                Face::File(id) => {
                    p.spawn(self.portraits.agent(id, face));
                }
                Face::Seat(seat, founder) => {
                    p.spawn(self.portraits.standalone(seat, founder, face));
                }
            }
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                min_width: px(0),
                row_gap: px(2),
                ..default()
            })
            .with_children(|p| {
                p.spawn(Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(self.label(row.name, font + 3., WHITE, true));
                    p.spawn(self.label(row.status, font, row.color, true));
                });
                for (mark, deed) in row.deeds {
                    self.marked(p, Some(mark), 0., &deed, font, MINT, true);
                }
                if !row.gains.is_empty() {
                    p.spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(14),
                        ..default()
                    })
                    .with_children(|p| {
                        for (mark, gain) in row.gains {
                            self.marked(p, Some(mark), 0., &gain, font, MUTED, false);
                        }
                    });
                }
                self.knack_labels(p, row.knacks, font);
                for ribbon in row.ribbons {
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(5),
                        ..default()
                    })
                    .with_children(|p| {
                        p.spawn(self.symbols.ribbon(ribbon, font + 7.));
                        p.spawn(self.label(
                            match ribbon {
                                Ribbon::Veteran => {
                                    "Veteran · Second uncanny slot and AP training open".to_owned()
                                }
                                _ => format!("Commendation  ·  {}", ribbon.title()),
                            },
                            font,
                            GOLD,
                            true,
                        ));
                    });
                }
            });
        });
    }

    fn knack_labels(
        &self,
        p: &mut ChildSpawnerCommands,
        knacks: Vec<(Knack, String, Progress)>,
        font: f32,
    ) {
        if !knacks.is_empty() {
            p.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(10),
                ..default()
            })
            .with_children(|p| {
                for (k, text, progress) in knacks {
                    let color = match progress {
                        Progress::Earned => GOLD,
                        Progress::OneAway => MINT,
                        Progress::Partial => MUTED,
                    };
                    p.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: px(4),
                        ..default()
                    })
                    .with_children(|p| {
                        p.spawn(self.icons.icon(k, font + 3., color));
                        p.spawn(self.label(text, font, color, progress != Progress::Partial));
                    });
                }
            });
        }
    }
}

#[derive(Component)]
pub(crate) struct ReportBody;
#[derive(Component)]
pub(super) struct ScrollThumb;

// The filing controls grow when there is testimony, a credit or a warning.
// Their actual top edge leaves room for the report even after changing recipients.
pub(super) fn fit(
    desk: Query<(&ComputedNode, &UiGlobalTransform), With<crate::city::CityPanel>>,
    mut panels: Query<&mut Node, With<ResultsPanel>>,
) {
    if let Ok((bounds, transform)) = desk.single()
        && bounds.size().y > 0.
        && let Ok(mut panel) = panels.single_mut()
    {
        let top = (transform.translation.y - bounds.size().y * 0.5) * bounds.inverse_scale_factor();
        let height = px((top - 24.).max(0.));
        if panel.max_height != height {
            panel.max_height = height;
        }
    }
}

pub(super) fn scroll(
    wheel: Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    keys: crate::controls::Keyboard,
    mut panels: Query<(&ComputedNode, &mut ScrollPosition), With<ReportBody>>,
    mut thumbs: Query<&mut Node, With<ScrollThumb>>,
) {
    use crate::controls::Bind::*;
    for (node, mut position) in &mut panels {
        let scale = node.inverse_scale_factor();
        let limit = (node.content_size().y - node.size().y).max(0.) * scale;
        let delta = if keys.pressed(Down) || keys.pressed(DownAlt) {
            node.size().y * scale * 0.85
        } else if keys.pressed(Up) || keys.pressed(UpAlt) {
            -node.size().y * scale * 0.85
        } else {
            wheel
                .as_ref()
                .map_or(0., |w| -crate::camera::wheel_steps(w.unit, w.delta) * 48.)
        };
        let y = (position.0.y + delta).clamp(0., limit);
        if y != position.0.y {
            position.0.y = y;
        }
        if let Ok(mut thumb) = thumbs.single_mut() {
            let ratio = if limit > 0. {
                node.size().y / node.content_size().y
            } else {
                0.
            };
            let height = px(node.size().y * scale * ratio);
            let top = px(y * ratio);
            if thumb.height != height || thumb.top != top {
                thumb.height = height;
                thumb.top = top;
            }
        }
    }
}
