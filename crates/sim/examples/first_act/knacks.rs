//! Snapshots after a successful filing. Count a partnership once, by service ID.
//! Include days without a mission and agents who did not return in the denominator.
use sim::soldiers::{Knack, Roster, Service};

pub(super) fn header() -> String {
    let names = Knack::ALL.map(|k| {
        let kind = if k.shared() {
            "pair"
        } else if k.uncanny() {
            "uncanny"
        } else {
            "ordinary"
        };
        format!("{kind}/{}/{}", k.name(), k.threshold())
    });
    format!(
        "seed,style,day,result,agent,partner,returned,uncanny_cap,prior_ordinary,{}",
        names.join(",")
    )
}

pub(super) fn record(
    prefix: &str,
    roster: &Roster,
    services: &[Service],
    emit: &mut impl FnMut(String),
) {
    let mut row = |id: u64, partner: u64, returned: bool, counts: [u8; Knack::ALL.len()]| {
        let values = counts.map(|n| n.to_string()).join(",");
        let (cap, prior) = if partner == 0 && id != 0 {
            let cap = roster
                .members()
                .iter()
                .find(|m| m.soldier.id.0 == id)
                .map_or(0, |m| m.soldier.knacks.uncanny_cap());
            let prior = services
                .iter()
                .map(|s| s.before())
                .find(|s| s.id.0 == id)
                .and_then(|s| {
                    Knack::ALL
                        .into_iter()
                        .find(|&k| !k.uncanny() && s.knacks.has(k))
                })
                .map_or("", Knack::name);
            (cap, prior)
        } else {
            (0, "")
        };
        emit(format!(
            "{prefix},{id},{partner},{},{cap},{prior},{values}",
            u8::from(returned)
        ));
    };
    if services.is_empty() {
        row(0, 0, false, [0; Knack::ALL.len()]);
    }
    for service in services {
        let id = service.before().id;
        let Some(agent) = service.after() else {
            row(id.0, 0, false, [0; Knack::ALL.len()]);
            continue;
        };
        row(id.0, 0, true, Knack::ALL.map(|k| agent.knacks.count(k)));
        for other in services
            .iter()
            .filter_map(|s| s.after())
            .filter(|s| s.id > id)
        {
            row(
                id.0,
                other.id.0,
                true,
                Knack::ALL.map(|k| roster.joint_progress(id, other.id, k)),
            );
        }
    }
}
