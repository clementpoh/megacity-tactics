//! Losing gear through a whole mission and its report (ADR 0024). The rules on the field are
//! tested in `battle/salvage.rs`.
#![allow(clippy::unwrap_used)]

use sim::{
    battle::{Command, Side},
    city::{Campaign, CityEvent, MissionPlan, Supply},
    equipment::{Item, MainWeapon},
    replay::{Command::Battle as Order, apply},
    results::{Disclosure, mission_report},
    soldiers::SoldierId,
};

const RIFLE: Item = Item::Main(MainWeapon::MarksmanRifle);

/// Send one agent out with a rifle and leave them there.
fn abandoned(recall: bool) -> (Campaign, MissionPlan, Vec<CityEvent>) {
    let (mut c, _) = Campaign::prototype();
    let agent = SoldierId(1);
    c.equip(agent, RIFLE).unwrap();
    let mut districts = c.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| c.incident(d).is_some()).unwrap();
    let mut plan = c.launch_with_squad(district, &[agent]).unwrap();
    assert!(plan.salvage);
    if recall {
        plan = c.play_without(sim::city::Rule::Salvage).unwrap();
    }
    let mut state = c.start_operation(plan);
    while state.battle().unwrap().outcome().is_none() {
        let battle = state.battle().unwrap();
        let active = battle.active().and_then(|id| battle.unit(id)).unwrap();
        let order = if active.side() == Side::Squad {
            Command::Abandon { unit: active.id() }
        } else {
            Command::EndTurn
        };
        apply(&mut state, &Order(order)).unwrap();
    }
    let report = mission_report(&state, plan.context);
    let news = c.debrief_with(&report, Disclosure::Suppress).unwrap();
    (c, plan, news)
}

#[test]
fn abandoning_an_agent_loses_their_gear_unless_the_dispatch_is_older() {
    let lost = CityEvent::GearLost {
        item: RIFLE,
        count: 1,
    };
    for (old, owned) in [(false, 1), (true, 2)] {
        let (c, plan, news) = abandoned(old);
        assert_eq!(plan.salvage, !old);
        assert_eq!(c.roster().missing().len(), 1);
        assert_eq!(news.contains(&lost), !old);
        assert_eq!(c.supply(RIFLE), Supply::Limited { free: owned, owned });
    }
}
