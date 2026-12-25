//! The player sees tomorrow's relationships, including claims on other cases,
//! without treating an unchosen testimony route as a commitment.
use super::{Campaign, FactionNames, Stance};
use sim::{city::invitation, grid::FactionId};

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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forecasts_flag_both_thresholds_and_a_return_to_neutral() {
        assert_eq!(line("Pax", 5, 6), "Pax +5 → +6 · Friendly");
        assert_eq!(line("Pax", -4, -6), "Pax -4 → -6 · Hostile");
        assert_eq!(line("Pax", -6, 0), "Pax -6 → +0 · Neutral");
        assert_eq!(line("Pax", 7, 6), "Pax +7 → +6");
    }
}
