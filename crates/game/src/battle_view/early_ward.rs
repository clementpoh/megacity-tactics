//! The order board never reveals a patient's diagnosis.
use sim::battle::early_ward::{Disposition, Report, Returnee, TRANSFER_STANDING, Ward};

pub(crate) fn briefing(who: Returnee) -> String {
    format!(
        "06:42 · {} and two patients are walking towards a sealed door. Get three people out. The nurse counts. Amarant wants custody.",
        who.name()
    )
}

pub(super) fn orders(w: Ward) -> [String; 4] {
    [
        format!("C20 {} · C21–22 patients", w.returnee.name()),
        "C23 nurse · Evacuate any three".into(),
        if w.checked {
            "06:42 · Someone called from inside".into()
        } else {
            "Blue · Check door log (save 1 day)".into()
        },
        if w.transfer {
            format!("Amarant care · +{TRANSFER_STANDING} if patients exit · +1 day")
        } else {
            format!(
                "Bureau care · Step on gold to transfer (+{TRANSFER_STANDING} standing, +1 day)"
            )
        },
    ]
}

pub(crate) fn outcome(r: Report) -> String {
    let fate = |d| match d {
        Disposition::Evacuated => "safe",
        Disposition::LeftBehind => "inside",
        Disposition::Died => "died",
    };
    format!(
        "{} {} · C21 {} · C22 {} · Nurse {}",
        r.ward.returnee.name(),
        fate(r.patients[0]),
        fate(r.patients[1]),
        fate(r.patients[2]),
        fate(r.nurse)
    )
}

pub(crate) fn door_log(r: Report) -> &'static str {
    if r.ward.checked {
        "06:42 · Call from inside"
    } else {
        "Door unchecked"
    }
}

pub(crate) fn record(r: Report) -> String {
    let log = door_log(r);
    let care = if r.recovered() == 0 {
        "No patients for screening".into()
    } else if r.ward.transfer {
        format!("Amarant care +{} · Records take an extra day", r.standing())
    } else {
        "Bureau care · Screen at HQ".into()
    };
    format!("{log} · {care}")
}
