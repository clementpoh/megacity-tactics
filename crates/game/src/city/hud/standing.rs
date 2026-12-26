//! The player sees tomorrow's relationships, including claims on other cases,
//! without treating an unchosen testimony route as a commitment.
use super::{Campaign, CityEvent, FactionNames, Stance, bureau, raid, research};
use sim::{
    city::{Tip, invitation},
    grid::FactionId,
};

fn line(name: &str, from: i32, to: i32) -> String {
    let status = match (invitation(from), invitation(to)) {
        (a, b) if a == b => "",
        (_, Some(Stance::Requested)) => " · Friendly",
        (_, Some(Stance::Uninvited | Stance::Raid(_))) => " · Hostile",
        (_, None) => " · Neutral",
    };
    format!("{name} {from:+} → {to:+}{status}")
}

pub(super) fn forecast(
    names: &FactionNames,
    before: &Campaign,
    after: &Campaign,
    host: FactionId,
) -> String {
    // A zero balance is absent from standings(). Union both lists so a
    // faction returning to neutral is retained and dual roles appear once.
    let ids = before
        .standings()
        .chain(after.standings())
        .map(|(id, _)| id)
        .filter(|&id| id != host && before.standing(id) != after.standing(id))
        .collect::<std::collections::BTreeSet<_>>();
    std::iter::once(host)
        .chain(ids)
        .map(|id| line(&names.name(id), before.standing(id), after.standing(id)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Use settlement events so expiry, rent and evictions follow the same order as filing.
pub(super) fn consequence(after: &Campaign, event: &CityEvent) -> Option<String> {
    Some(match *event {
        CityEvent::Evicted { outpost, work } => {
            let lost = work.map_or_else(String::new, |p| format!(" · Lose {}", research::name(p)));
            format!("Evicted from {}{lost}", bureau::premises(outpost))
        }
        CityEvent::Payday { wages, rent, late } if wages > 0 || rent > 0 => {
            let warning = if late { " · Late rent" } else { "" };
            format!("Wages −{wages} · Rent −{rent}{warning}")
        }
        CityEvent::TipOff {
            tip: Tip::Raid(target),
            ..
        } => {
            format!("Raid in two days · {}", raid::wanted(after, target))
        }
        CityEvent::RaidWarning(target) => {
            format!("Raid tomorrow · {}", raid::wanted(after, target))
        }
        CityEvent::RaidersArrived(target) => {
            format!("Raid at HQ · {}", raid::wanted(after, target))
        }
        CityEvent::ClinicTreated { count, secrecy } => {
            format!("Clinic · {count} treated · Secrecy −{secrecy}")
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_names_evicted_work_and_late_rent() {
        let (c, _) = Campaign::prototype();
        let lost = CityEvent::Evicted {
            outpost: sim::outposts::Outpost::Workshop,
            work: Some(sim::projects::Project::PlatePattern),
        };
        assert_eq!(
            consequence(&c, &lost).as_deref(),
            Some("Evicted from Caisson workshop · Lose Plate pattern")
        );
        let bill = CityEvent::Payday {
            wages: 3,
            rent: 4,
            late: true,
        };
        assert_eq!(
            consequence(&c, &bill).as_deref(),
            Some("Wages −3 · Rent −4 · Late rent")
        );
    }

    #[test]
    fn forecasts_flag_both_thresholds_and_a_return_to_neutral() {
        assert_eq!(line("Pax", 5, 6), "Pax +5 → +6 · Friendly");
        assert_eq!(line("Pax", -4, -6), "Pax -4 → -6 · Hostile");
        assert_eq!(line("Pax", -6, 0), "Pax -6 → +0 · Neutral");
        assert_eq!(line("Pax", 7, 6), "Pax +7 → +6");
    }
}
