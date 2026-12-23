//! A three-report filing desk on the title screen. Never attaches a campaign.
use super::{
    paper::{CREAM, DIM, GOLD, INK, label},
    *,
};
use crate::keycap;
use sim::{
    city::DAILY_GRANT,
    disclosure::{FILES, Receipt, Record, Route, Trial},
};

const CASES: [(&str, &str); FILES] = [
    (
        "The night register",
        "A clerk found staff listed as patients before their shift began.",
    ),
    (
        "The locked ward",
        "A porter saw Amarant move the missing staff through a sealed ward.",
    ),
    (
        "The discharge slips",
        "A nurse found forged signatures on every discharge slip.",
    ),
];

fn name(route: Route) -> &'static str {
    match route {
        Route::Suppress => "Suppress",
        Route::Pax => "Selective   /   Pax Mutual",
        Route::Panorama => "Selective   /   Panorama",
        Route::Senate => "Selective   /   Senate",
        Route::Publish => "Publish",
    }
}

fn record(r: Receipt) -> &'static str {
    match r.route.record() {
        Record::CoverStory => "Routine incident. The evidence stays at the Bureau.",
        Record::NamedReferral => "Pax gets the evidence and the source’s name.",
        Record::RedactedStory => "Panorama exposes Amarant and conceals the source.",
        Record::SealedBrief => "The Senate classifies the intelligence. No public story.",
        Record::PublicTestimony => "The Bureau publishes the evidence and horror accounts.",
    }
}

#[derive(Resource, Default)]
pub(super) struct Desk {
    trial: Trial,
    selected: usize,
}

#[derive(Component)]
pub(super) struct Root;
#[derive(Component, Clone, Copy)]
pub(super) enum Button {
    Preview(usize),
    Confirm,
    Leave,
}

pub(super) fn input(
    mut commands: Commands,
    mut desk: ResMut<Desk>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform, &Button)>,
    roots: Query<Entity, With<Root>>,
) {
    let click = if mouse.just_pressed(SELECT) {
        windows
            .single()
            .ok()
            .and_then(Window::physical_cursor_position)
            .and_then(|point| {
                buttons
                    .iter()
                    .find(|(node, transform, _)| node.contains_point(**transform, point))
                    .map(|(_, _, b)| *b)
            })
    } else {
        None
    };
    if keys.just_pressed(BACK) || matches!(click, Some(Button::Leave)) {
        for root in &roots {
            commands.entity(root).despawn();
        }
        commands.remove_resource::<Desk>();
    } else if let Some(Button::Preview(i)) = click {
        desk.selected = i;
    } else if keys.any_just_pressed(TITLE_ACCEPT) || matches!(click, Some(Button::Confirm)) {
        let route = Route::ALL[desk.selected];
        if desk.trial.file(route).is_none() {
            desk.trial = Trial::default();
        }
        desk.selected = 0;
    } else if desk.trial.report().is_some() {
        let n = Route::ALL.len();
        if keys.just_pressed(TITLE_PREVIOUS) {
            desk.selected = (desk.selected + n - 1) % n;
        } else if keys.any_just_pressed(TITLE_NEXT) {
            desk.selected = (desk.selected + 1) % n;
        }
    }
}

pub(super) fn draw(
    mut commands: Commands,
    desk: Res<Desk>,
    roots: Query<Entity, With<Root>>,
    windows: Query<&Window>,
    assets: Option<Res<AssetServer>>,
    mut last: Local<Vec2>,
) {
    let size = windows
        .single()
        .map_or(Vec2::new(1280., 720.), Window::size);
    if !desk.is_changed() && *last == size && !roots.is_empty() {
        return;
    }
    *last = size;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let font = |path: &'static str| assets.as_ref().map(|a| a.load(path)).unwrap_or_default();
    let regular = font("fonts/FiraSans-Regular.ttf");
    let bold = font("fonts/FiraSans-Bold.ttf");
    let s = (size.y / 700.).min(size.x / 1040.);
    let block = |x: f32, y: f32, w: f32, h: f32| Node {
        position_type: PositionType::Absolute,
        left: px(x * s),
        top: px(y * s),
        width: px(w * s),
        height: px(h * s),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(14. * s)),
        column_gap: px(10. * s),
        ..default()
    };
    let line = |p: &mut ChildSpawnerCommands, x, y, text: String, points: f32, color| {
        p.spawn(block(x, y, 980. - x, 34.)).with_children(|p| {
            p.spawn(label(
                text,
                if points >= 20. { &bold } else { &regular },
                points * s,
                0.,
                color,
            ));
        });
    };
    let history = desk.trial.history();
    let i = history.len();
    let (funds, heat, secrecy) = desk.trial.balances();
    let panel = Color::srgb(0.055, 0.18, 0.21);
    let mint = Color::srgb(0.52, 0.94, 0.82);
    let standing = |p: &mut ChildSpawnerCommands, r: Receipt| {
        let a = r.standing;
        line(
            p,
            360.,
            397.,
            format!(
                "Amarant {:+}     Pax {:+}     Panorama {:+}     Senate {:+}",
                a.host, a.pax, a.panorama, a.senate
            ),
            18.,
            CREAM,
        );
    };
    let contents = |p: &mut ChildSpawnerCommands| {
        line(
            p,
            24.,
            18.,
            "BUREAU OF CIVIC ASSURANCE     /     GLASSHOUSE FILES     /     STANDALONE RULES"
                .into(),
            16.,
            GOLD,
        );
        line(
            p,
            24.,
            118.,
            format!(
                "Funds   {funds}          District heat   {heat}          Secrecy   {secrecy}          Filed   {i} / {FILES}"
            ),
            20.,
            mint,
        );
        let confirm = if let Some(r) = desk.trial.preview(Route::ALL[desk.selected]) {
            let (title, clue) = CASES[i];
            line(p, 24., 54., title.into(), 31., CREAM);
            line(p, 24., 88., clue.into(), 18., DIM);
            for (j, route) in Route::ALL.into_iter().enumerate() {
                let active = j == desk.selected;
                p.spawn((
                    Button::Preview(j),
                    block(36., 180. + j as f32 * 58., 310., 49.),
                    BackgroundColor(if active { GOLD } else { panel }),
                ))
                .with_children(|p| {
                    p.spawn(label(
                        name(route),
                        &bold,
                        19. * s,
                        0.,
                        if active { INK } else { CREAM },
                    ));
                });
            }
            let (witnesses, scrutiny) = desk.trial.report().expect("preview of an open report");
            line(
                p,
                360.,
                175.,
                format!(
                    "{witnesses} witnesses     /     Mission heat +{scrutiny}     /     Next morning"
                ),
                17.,
                GOLD,
            );
            line(p, 360., 214., record(r).into(), 19., CREAM);
            let note = match r.route {
                Route::Pax if r.assistance > 0 => {
                    format!("Pax traces a lead. Next mission heat −{}.", r.assistance)
                }
                Route::Pax => "Pax opens a case. No further missions in this trial.".into(),
                Route::Senate => format!(
                    "Stipend +{} · Cover applies now in trials and next mission in campaigns.",
                    r.stipend
                ),
                Route::Panorama => [
                    "“Staff admitted as patients before clocking in”",
                    "“Missing workers taken to sealed ward”",
                    "“Someone signed the workers out for them”",
                ][i]
                    .into(),
                Route::Publish => "The full account may put the city on alert.".into(),
                Route::Suppress => "Amarant welcomes the Bureau’s discretion.".into(),
            };
            line(p, 360., 245., note, 17., DIM);
            line(
                p,
                360.,
                288.,
                format!(
                    "Fee +{}     Grant +{}     Charge {}     Exposé {}",
                    r.fee, DAILY_GRANT, -r.charge, -r.cut
                ),
                18.,
                CREAM,
            );
            line(
                p,
                360.,
                326.,
                format!(
                    "Funds   {}          Heat   {}          Secrecy   {}",
                    r.funds, r.heat, r.secrecy
                ),
                22.,
                mint,
            );
            line(
                p,
                360.,
                368.,
                "Projected standing from all filings".into(),
                16.,
                GOLD,
            );
            standing(p, r);
            let warning = if r.inquiry {
                "Pax opens an inquiry. The district closes."
            } else if r.secrecy <= sim::pressure::PANIC_LEVEL {
                "Public alarm. Further wins pay less."
            } else {
                "An exposé cuts funds at 12 heat. An inquiry opens at 18."
            };
            line(p, 360., 432., warning.into(), 16., GOLD);
            line(
                p,
                24.,
                489.,
                history.last().map_or_else(
                    || {
                        "Choose a route to preview it. File once to advance to the next report."
                            .into()
                    },
                    |prev| {
                        format!(
                            "Last filing    /    {}     ·     {}",
                            name(prev.route),
                            record(*prev)
                        )
                    },
                ),
                17.,
                DIM,
            );
            "File report"
        } else {
            line(p, 24., 54., "Glasshouse reports filed".into(), 31., CREAM);
            line(
                p,
                24.,
                88.,
                "Three reports filed. These decisions stay in this playtest.".into(),
                18.,
                DIM,
            );
            for (j, r) in history.iter().enumerate() {
                let y = 175. + j as f32 * 64.;
                line(
                    p,
                    24.,
                    y,
                    format!("{}    /    {}", CASES[j].0, name(r.route)),
                    20.,
                    GOLD,
                );
                line(p, 24., y + 28., record(*r).into(), 18., CREAM);
            }
            if let Some(&r) = history.last() {
                line(
                    p,
                    24.,
                    394.,
                    "Final standing from filings".into(),
                    18.,
                    GOLD,
                );
                standing(p, r);
                if r.inquiry {
                    line(
                        p,
                        24.,
                        460.,
                        "Pax opens an inquiry. The district closes.".into(),
                        18.,
                        GOLD,
                    );
                }
            }
            "Try again"
        };
        for (x, b, key, text) in [
            (36., Button::Leave, keycap::ESC, "Playtests"),
            (714., Button::Confirm, keycap::ENTER, confirm),
        ] {
            p.spawn((b, block(x, 552., 250., 54.), BackgroundColor(panel)))
                .with_children(|p| {
                    keycap::cap(p, &bold, key);
                    p.spawn(label(text, &bold, 19. * s, 0., CREAM));
                });
        }
        if i < FILES {
            p.spawn(block(336., 552., 340., 54.)).with_children(|p| {
                keycap::cap(p, &regular, TITLE_PREVIOUS);
                keycap::cap(p, &regular, TITLE_NEXT[0]);
                p.spawn(label("Preview a route", &regular, 17. * s, 0., DIM));
            });
        }
    };
    commands
        .spawn((
            Root,
            GlobalZIndex(120),
            Node {
                position_type: PositionType::Absolute,
                left: px((size.x - 1000. * s) / 2.),
                top: px((size.y - 640. * s) / 2.),
                width: px(1000. * s),
                height: px(640. * s),
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.98)),
        ))
        .with_children(contents);
}
