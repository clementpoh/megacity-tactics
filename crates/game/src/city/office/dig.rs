//! The levels dug below the house. Each level keeps the house's three bays.
//! The deeper the level, the older and plainer the stone.
use super::*;
use sim::headquarters::Level;

const HALF_BAY: f32 = BAY_WIDTH * 0.5;
/// Floor to floor on a dug level, a little lower than the house.
pub(super) const LEVEL_HEIGHT: f32 = 3.;
/// The underside of the house footing.
const FOOTING: f32 = -5.6;
const EARTH: Paint = Paint(Finish::Canvas, 0x362b24);
const TIMBER: Paint = Paint(Finish::Oak, 0x553b28);

/// The floor slab of a dug level, counted from 1.
pub(super) fn floor(depth: u8) -> f32 {
    FOOTING - LEVEL_HEIGHT * f32::from(depth)
}

/// Where a bay's fittings sit on a dug level.
pub(super) fn bay(depth: u8, bay: u8) -> Vec3 {
    v((f32::from(bay) - 1.) * BAY_WIDTH, floor(depth), 0.)
}

/// Tour each assignable bay. The stack and the door each have one focal point.
pub(super) struct Stop {
    depth: u8,
    bay: u8,
    level: Level,
}

pub(super) fn stops(depth: u8) -> impl Iterator<Item = Stop> {
    (1..=depth).zip(LEVELS).flat_map(|(depth, level)| {
        let middle = BAYS / 2;
        let columns = match level {
            Level::Bays => 0..BAYS,
            Level::RecordsStack | Level::Archive => middle..middle + 1,
        };
        columns.map(move |bay| Stop { depth, bay, level })
    })
}

pub(super) fn stop(depth: u8, index: usize) -> Option<Stop> {
    stops(depth).nth(index.checked_sub(HOUSE_VIEWS)?)
}

impl Stop {
    pub(super) fn centre(&self) -> Vec3 {
        bay(self.depth, self.bay) + up(LEVEL_HEIGHT * 0.5)
    }

    fn work(&self, c: &Campaign) -> Option<(Room, u64)> {
        let (Order::Build { depth, bay, room }, left) = c.headquarters().order(c.day())? else {
            return None;
        };
        (depth == self.depth && bay == self.bay).then_some((room, left))
    }

    pub(super) fn mark(&self, c: &Campaign) -> Mark {
        match self.level {
            Level::RecordsStack => Mark::Symbol(Symbol::EvidenceRoom),
            Level::Archive => Mark::Symbol(Symbol::ArchiveRoom),
            Level::Bays => c
                .headquarters()
                .bay(self.depth, self.bay)
                .or_else(|| self.work(c).map(|(room, _)| room))
                .map_or(Mark::Crest(Crest::Vigil), |room| {
                    Mark::Symbol(Symbol::room(room))
                }),
        }
    }

    pub(super) fn desk(&self, c: &Campaign) -> (String, Option<(Desk, &'static str)>) {
        let level = self.depth;
        match self.level {
            Level::RecordsStack => (format!("Level {level}   ·   Founding records stack"), None),
            Level::Archive => (
                format!("Level {level}   ·   Archive door   ·   Seal intact"),
                None,
            ),
            Level::Bays => {
                let place = format!("Level {level}   ·   Bay {}", self.bay + 1);
                if let Some((room, left)) = self.work(c) {
                    let days = crate::city::days_text(left);
                    return (
                        format!("{place}   ·   Building {}   ·   {days} left", room.name()),
                        None,
                    );
                }
                if let Some(room) = c.headquarters().bay(level, self.bay) {
                    let link = room_link(room, !c.captives().is_empty());
                    (format!("{place}   ·   {}", room.name()), Some(link))
                } else {
                    (format!("{place}   ·   Empty"), None)
                }
            }
        }
    }
}

fn wall(level: Level) -> Paint {
    match level {
        Level::Bays => Paint(Finish::Concrete, 0xb8ab97),
        Level::RecordsStack => Paint(Finish::Limestone, 0x9d8c72),
        Level::Archive => Paint(Finish::Limestone, 0x6f6252),
    }
}

/// The ground beside and below the dig. Undug levels are filled separately.
pub(super) fn ground() -> Batch {
    let mut m = Batch::default();
    for s in [-1., 1.] {
        m.block(
            v(s * (HALF_WIDTH + 0.15 + 50.), -35.34, 0.389),
            v(100., 60., 2.5),
            0.,
            EARTH,
        );
    }
    let bottom = floor(sim::headquarters::LEVELS.len() as u8);
    let deep = bottom - 0.11 - (-65.34);
    m.block(
        v(0., -65.34 + deep * 0.5, 0.389),
        v(2. * HALF_WIDTH + 0.3, deep, 2.5),
        0.,
        EARTH,
    );
    let cap = floor(1) - 0.11 + LEVEL_HEIGHT;
    m.block(
        v(0., (cap - 5.34) * 0.5, 0.389),
        v(2. * HALF_WIDTH + 0.3, -5.34 - cap, 2.5),
        0.,
        EARTH,
    );
    m
}

/// Packed earth where a level is not dug yet: the side bays, or the centre
/// bay, where each dig starts.
pub(super) fn fill(depth: u8, centre: bool) -> Batch {
    let mut m = Batch::default();
    let y = floor(depth) - 0.11;
    let spans: &[(f32, f32)] = if centre {
        &[(0., BAY_WIDTH)]
    } else {
        &[
            (-BAY_WIDTH - 0.075, BAY_WIDTH + 0.15),
            (BAY_WIDTH + 0.075, BAY_WIDTH + 0.15),
        ]
    };
    for &(x, width) in spans {
        m.block(
            v(x, y + LEVEL_HEIGHT * 0.5, 0.389),
            v(width, LEVEL_HEIGHT, 2.5),
            0.,
            EARTH,
        );
        // Strata lines in the cut face, so each level reads as its own dig.
        m.block(
            v(x, y + LEVEL_HEIGHT - 0.04, 1.645),
            v(width, 0.03, 0.02),
            0.,
            EARTH.tint(0x4a3c31),
        );
    }
    m
}

/// Floor, back wall and piers of one dug bay.
pub(super) fn shell(level: Level) -> Batch {
    let mut m = Batch::default();
    let stone = wall(level);
    m.block(
        v(0., 0.02, 0.),
        v(BAY_WIDTH, 0.26, 3.24),
        0.,
        stone.tint(0x8a7d6a),
    );
    let back = -1.34;
    m.block(
        v(0., LEVEL_HEIGHT * 0.5, back - 0.08),
        v(BAY_WIDTH, LEVEL_HEIGHT, 0.16),
        0.,
        stone,
    );
    for s in [-1., 1.] {
        m.block(
            v(s * (HALF_BAY - 0.12), LEVEL_HEIGHT * 0.5, 0.),
            v(0.24, LEVEL_HEIGHT, 3.28),
            0.,
            stone.tint(0xd8c9ae),
        );
    }
    // The ceiling is the slab of the level above, with a lintel at the cut.
    m.block(
        v(0., LEVEL_HEIGHT - 0.06, 1.5),
        v(BAY_WIDTH, 0.12, 0.22),
        0.,
        stone.tint(0x5a5045),
    );
    match level {
        Level::Bays => {
            // Cast concrete: shuttering lines across the back wall.
            for h in [0.8, 1.6, 2.4] {
                m.block(
                    v(0., h, back + 0.005),
                    v(BAY_WIDTH - 0.5, 0.018, 0.01),
                    0.,
                    stone.tint(0x8f8374),
                );
            }
        }
        Level::RecordsStack | Level::Archive => {
            // Founding-era coursed stone, taller courses the deeper it goes.
            let course = if level == Level::Archive { 0.75 } else { 0.5 };
            let mut h = course;
            while h < LEVEL_HEIGHT {
                m.block(
                    v(0., h, back + 0.005),
                    v(BAY_WIDTH - 0.5, 0.022, 0.01),
                    0.,
                    stone.tint(0x4c4339),
                );
                h += course;
            }
        }
    }
    bulb(&mut m);
    m
}

fn bulb(m: &mut Batch) {
    let p = v(0., LEVEL_HEIGHT - 0.12, 0.1);
    m.disk(p - up(0.25), 0.012, 0.25, IRON);
    m.drum(p - up(0.38), 0.05, 0.07, 0.13, 8, LIGHT);
}

/// A dug bay with nothing built yet: shoring, a few stacked boards.
pub(super) fn empty() -> Batch {
    let mut m = Batch::default();
    for s in [-1., 1.] {
        let x = s * 1.6;
        m.block(v(x, 1.4, -1.05), v(0.16, 2.6, 0.16), 0., TIMBER);
        m.block(v(x, 2.75, -0.6), v(0.16, 0.16, 1.1), 0., TIMBER);
    }
    for j in 0..4 {
        m.block(
            v(-0.4, 0.2 + j as f32 * 0.07, 0.35),
            v(1.6, 0.06, 0.24),
            0.04 * j as f32,
            TIMBER.tint(0x8a6440),
        );
    }
    crate_box(&mut m, v(1.1, 0.15, 0.25), 0.66);
    m
}

/// The founding records stack: open oak stacks across every bay.
pub(super) fn records() -> Batch {
    let mut m = Batch::default();
    rooms::shelves(&mut m, &[-2.226, -1.59, -0.33, 0.33, 1.59, 2.226]);
    details::trunk(&mut m, v(-0.95, 0.15, 0.55), DARK);
    m
}

/// The level the crew is digging, drawn from its centre bay: a raw earth
/// face, props and the work lamp.
pub(super) fn digging() -> Batch {
    let mut m = Batch::default();
    // The face is cut back to the middle of the bay, behind the work lamp.
    m.block(
        v(0., LEVEL_HEIGHT * 0.5 - 0.11, -1.05),
        v(BAY_WIDTH, LEVEL_HEIGHT, 0.7),
        0.,
        EARTH.tint(0x9a7a5c),
    );
    m.block(
        v(0., -0.05, 0.4),
        v(BAY_WIDTH, 0.12, 2.4),
        0.,
        EARTH.tint(0xa58668),
    );
    for s in [-1., 1.] {
        m.block(v(s * 1.9, 1.4, 0.35), v(0.16, 2.8, 0.16), 0., TIMBER);
    }
    m.block(v(0., 2.8, 0.35), v(4.0, 0.18, 0.18), 0., TIMBER);
    pendant(&mut m, -1., 2., SUN);
    for j in 0..3 {
        crate_box(&mut m, v(-1.2 + j as f32 * 0.55, 0., 0.95), 0.5);
    }
    m
}
