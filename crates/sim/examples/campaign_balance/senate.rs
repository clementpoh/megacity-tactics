//! Observe two quarters without changing the campaign. Vote rules are compared
//! on the same records in scripts/summarize_senate.py.
use super::{Pacing, Policy, Route, Variant, simulate};
use sim::{city::HOSTILE, pressure, sites::SENATE};

const QUARTER: u32 = 90;
const BRIEFING: u32 = QUARTER - 30;

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let usage = "usage: campaign_balance senate <seed count> <first seed>";
    let count = args
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&n| n > 0)
        .ok_or(usage)?;
    let first = args
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .ok_or(usage)?;
    if args.next().is_some() {
        return Err(usage.into());
    }
    println!(
        "seed,policy,day,senate,hostile,secrecy,alarm,funds,debt_days,wins,losses,ignored,stalls,aid,outbreaks,districts"
    );
    for seed in first..=first.checked_add(count - 1).ok_or(usage)? {
        trial(seed)?;
    }
    Ok(())
}

fn trial(seed: u64) -> Result<(), String> {
    use Policy::{LoudPublish, Passive, Routed, RoutedCash};
    let senate = Routed(Route::Senate);
    let publish = Routed(Route::Publish);
    let suppress = Routed(Route::Suppress);
    for (name, initial, second, variant) in [
        ("wait", Passive, Passive, Variant::Team),
        ("suppress", suppress, suppress, Variant::Team),
        ("publish", publish, publish, Variant::Team),
        ("senate", senate, senate, Variant::Team),
        ("cash", RoutedCash, RoutedCash, Variant::Team),
        ("skip_fourth", RoutedCash, RoutedCash, Variant::SkipFourth),
        ("loud_publish", LoudPublish, LoudPublish, Variant::Team),
        ("publish_loud", publish, LoudPublish, Variant::Team),
        ("wait_senate", Passive, senate, Variant::Team),
        ("publish_senate", publish, senate, Variant::Team),
    ] {
        simulate(
            seed,
            2 * QUARTER,
            initial,
            Pacing::CurrentFrom(1),
            variant,
            |day, city, m, policy| {
                if matches!(day % QUARTER, 0 | BRIEFING) {
                    let standing = city.standing(SENATE);
                    let secrecy = city.secrecy();
                    let outbreaks = city
                        .districts()
                        .iter()
                        .filter(|d| city.conditions(d.id).spread >= pressure::OUTBREAK)
                        .count();
                    println!(
                        "{seed},{name},{day},{standing},{},{secrecy},{},{},{},{},{},{},{},{},{outbreaks},{}",
                        u8::from(standing <= HOSTILE),
                        u8::from(secrecy <= pressure::PANIC_LEVEL),
                        city.funding(),
                        m.debt_days,
                        m.wins,
                        m.losses,
                        m.ignored,
                        m.stalls,
                        m.aid,
                        city.districts().len()
                    );
                }
                if day == QUARTER { second } else { policy }
            },
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testimony_policy_changes_only_after_the_vote() -> Result<(), String> {
        let mut visits = 0;
        let (city, metrics) = simulate(
            1,
            QUARTER + 1,
            Policy::Passive,
            Pacing::CurrentFrom(1),
            Variant::Team,
            |day, city, metrics, policy| {
                visits += 1;
                assert_eq!(day, visits);
                assert_eq!(city.day(), u64::from(day) + 1);
                if day <= QUARTER {
                    assert_eq!(policy, Policy::Passive);
                    assert_eq!(metrics.wins + metrics.losses, 0);
                }
                if day == QUARTER {
                    Policy::Routed(Route::Senate)
                } else {
                    policy
                }
            },
        )?;
        assert_eq!(visits, QUARTER + 1);
        assert_eq!(city.day(), u64::from(QUARTER) + 2);
        assert_eq!(metrics.wins + metrics.losses, 1);
        Ok(())
    }
}
