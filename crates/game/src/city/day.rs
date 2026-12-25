//! A day passing over the miniature: dusk, lit windows, dawn, then each new case in turn.
//! The campaign has already moved on. This only paces what the map shows, and any key ends it.
use super::{
    CityLayer,
    landmarks::address,
    view::{Flight, smooth},
};
use bevy::prelude::*;
use sim::{city::CityEvent, sites::Building};

/// The lights are lowest from here, so the wards change where nobody sees them do it.
const DARK: f32 = 1.1;
const DAWN: f32 = 1.9;
const NIGHT: f32 = 3.1;
const ARRIVAL: f32 = 1.9;
/// The case's marker drops once the camera has turned towards it.
const REVEAL: f32 = 0.45;
const RETURN: f32 = 0.6;

#[derive(Resource, Clone, Debug, PartialEq)]
pub(super) struct Passing {
    elapsed: f32,
    arrivals: Vec<(CityEvent, Building)>,
}

/// What the caption under a passing day says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Caption {
    Night,
    Case(CityEvent, Building),
}

impl Passing {
    pub fn new(events: &[CityEvent]) -> Self {
        Self {
            elapsed: 0.,
            arrivals: events
                .iter()
                .filter_map(|e| match e {
                    CityEvent::IncidentOpened { location, .. } => Some((*e, location.building())),
                    // They come to the office, which has a marker of its own.
                    CityEvent::RaidersArrived(_) => Some((*e, Building::Office)),
                    _ => None,
                })
                .collect(),
        }
    }

    /// The day already went by in the field. Only its new cases are left to show.
    pub fn after_mission(events: &[CityEvent]) -> Option<Self> {
        let day = Self::new(events);
        (!day.arrivals.is_empty()).then_some(Self {
            elapsed: NIGHT,
            ..day
        })
    }

    fn length(&self) -> f32 {
        NIGHT
            + if self.arrivals.is_empty() {
                0.
            } else {
                ARRIVAL * self.arrivals.len() as f32 + RETURN
            }
    }

    /// 0 in daylight, 1 in the dead of night.
    pub fn night(&self) -> f32 {
        if self.elapsed < DAWN {
            smooth(self.elapsed / DARK)
        } else {
            1. - smooth((self.elapsed - DAWN) / (NIGHT - DAWN))
        }
    }

    /// Whether the map may show the new day's wards and closed cases.
    pub fn turned(&self) -> bool {
        self.elapsed >= DARK
    }

    /// Whether a case in this building has had its moment, or never needed one.
    pub fn revealed(&self, building: Building) -> bool {
        self.arrivals
            .iter()
            .position(|(_, b)| *b == building)
            .is_none_or(|i| self.elapsed >= NIGHT + ARRIVAL * i as f32 + REVEAL)
    }

    fn current(&self) -> Option<usize> {
        let since = self.elapsed - NIGHT;
        (since >= 0. && !self.arrivals.is_empty())
            .then(|| ((since / ARRIVAL) as usize).min(self.arrivals.len() - 1))
    }

    pub fn caption(&self) -> Caption {
        self.current().map_or(Caption::Night, |i| {
            let (event, building) = self.arrivals[i];
            Caption::Case(event, building)
        })
    }

    /// Where the camera leans, and how far, from 0 at the overview to 1.
    pub fn lean(&self) -> Option<(Vec3, f32)> {
        let i = self.current()?;
        let target = |i: usize| address(self.arrivals[i].1).target();
        let since = self.elapsed - NIGHT - ARRIVAL * i as f32;
        let arrive = smooth(since / REVEAL);
        if i > 0 {
            // Pan from the last case to this one without pulling back in between.
            let leave = 1. - smooth((since - ARRIVAL) / RETURN);
            return Some((target(i - 1).lerp(target(i), arrive), leave));
        }
        let leave = if self.arrivals.len() == 1 {
            1. - smooth((since - ARRIVAL) / RETURN)
        } else {
            1.
        };
        Some((target(0), arrive * leave))
    }
}

/// Run the clock and let any key or button end it. The press goes no further, so skipping
/// a night cannot also wait another day or answer a case.
pub(super) fn advance(
    mut commands: Commands,
    time: Res<Time>,
    mut passing: ResMut<Passing>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Option<ResMut<ButtonInput<MouseButton>>>,
) {
    let mut skip = keys.get_just_pressed().next().is_some();
    keys.clear();
    if let Some(mut mouse) = mouse {
        skip |= mouse.get_just_pressed().next().is_some();
        mouse.clear();
    }
    passing.elapsed += time.delta_secs();
    if skip || passing.elapsed >= passing.length() {
        commands.remove_resource::<Passing>();
    }
}

/// Whether the map may already show this building's case.
pub(super) fn shown(passing: Option<&Passing>, flight: Option<&Flight>, at: Building) -> bool {
    passing
        .or(flight.and_then(|f| f.then.as_ref()))
        .is_none_or(|p| p.revealed(at))
}

/// The wards wait for the dark before they change.
pub(super) fn settled(
    passing: Option<Res<Passing>>,
    city: Res<CityLayer>,
    mut due: Local<bool>,
) -> bool {
    *due |= city.is_changed();
    let ready = *due && passing.is_none_or(|p| p.turned());
    if ready {
        *due = false;
    }
    ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::city::Campaign;

    fn at(day: &Passing, elapsed: f32) -> Passing {
        Passing {
            elapsed,
            ..day.clone()
        }
    }

    /// The first day of a prototype campaign that opens `n` cases.
    fn day(n: usize) -> Passing {
        let (mut c, _) = Campaign::prototype();
        for _ in 0..60 {
            let day = Passing::new(&c.wait().expect("no mission is under way"));
            if day.arrivals.len() == n {
                return day;
            }
        }
        panic!("no day opened {n} cases");
    }

    #[test]
    fn night_falls_and_lifts_before_the_first_case_arrives() {
        for day in [Passing::new(&[]), day(1), day(2)] {
            assert_eq!(day.night(), 0.);
            assert_eq!(at(&day, DARK).night(), 1.);
            assert_eq!(at(&day, DAWN).night(), 1.);
            assert_eq!(at(&day, NIGHT).night(), 0.);
            assert!(!at(&day, DARK - 0.01).turned());
            assert_eq!(at(&day, NIGHT - 0.01).caption(), Caption::Night);
            assert_eq!(at(&day, NIGHT - 0.01).lean(), None);
        }
    }

    #[test]
    fn raiders_at_the_office_arrive_like_a_case() {
        let papers = sim::city::Target::Papers(sim::projects::Project::PlatePattern);
        let event = CityEvent::RaidersArrived(papers);
        let day = Passing::new(&[event]);
        assert!(!day.revealed(Building::Office));
        let there = at(&day, NIGHT + REVEAL);
        assert!(there.revealed(Building::Office));
        assert_eq!(there.caption(), Caption::Case(event, Building::Office));
        assert_eq!(there.lean(), Some((address(Building::Office).target(), 1.)));
    }

    #[test]
    fn cases_appear_one_at_a_time_and_the_camera_comes_home() {
        let day = day(2);
        let (first, second) = (day.arrivals[0].1, day.arrivals[1].1);
        let shown = |t: f32| {
            let day = at(&day, t);
            (day.revealed(first), day.revealed(second))
        };
        assert_eq!(shown(NIGHT), (false, false));
        assert_eq!(shown(NIGHT + REVEAL), (true, false));
        assert_eq!(shown(NIGHT + ARRIVAL + REVEAL), (true, true));
        // A building with no news is never held back.
        assert!(
            day.revealed(Building::Plaza) || first == Building::Plaza || second == Building::Plaza
        );
        let mut last = 0.;
        let mut t = NIGHT;
        while t < day.length() {
            let (_, lean) = at(&day, t).lean().expect("a case to look at");
            assert!((lean - last).abs() < 0.2, "the camera jumps at {t}");
            last = lean;
            t += 1. / 60.;
        }
        assert!(last < 0.01);
    }

    #[test]
    fn a_mission_day_shows_only_its_new_cases() {
        assert_eq!(Passing::after_mission(&[]), None);
        let events: Vec<_> = day(1).arrivals.iter().map(|a| a.0).collect();
        let day = Passing::after_mission(&events).expect("one new case");
        assert_eq!(day.night(), 0.);
        assert!(day.turned());
        assert!(matches!(day.caption(), Caption::Case(..)));
    }
}
