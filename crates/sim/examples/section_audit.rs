//! One deterministic, fog-limited trial per area, wing and contract.
#[path = "campaign_balance/orders.rs"]
mod orders;
use sim::{
    city::{MissionPlan, PROTOTYPE_SEED, prototype_districts},
    objectives::Task,
    results::{MissionContext, Stance},
    sites::Building,
};
use std::collections::BTreeSet;

fn main() -> Result<(), String> {
    let mut families = BTreeSet::new();
    println!("area,wing,site,levels,task,hash,outcome");
    for location in Building::all().flat_map(Building::locations) {
        let area = location.area();
        let wing = location.wing();
        if !families.insert((area, wing == sim::sites::Wing::Service)) {
            continue;
        }
        let host = location.building();
        let ward = prototype_districts()
            .into_iter()
            .find(|d| d.id == host.district())
            .ok_or("missing district")?;
        for task in Task::ALL {
            let plan = MissionPlan {
                response: sim::city::ResponseRules::CURRENT,
                early_ward: None,
                third_shift: None,
                two_taps: None,
                contact: None,
                graft: None,
                aid: Default::default(),
                raid: None,
                stoker: None,
                large_stoker: false,
                opening: None,
                changed: sim::city::Changed::Silva,
                issue: None,
                crew: None,
                salvage: false,
                spread: false,
                goods: false,
                breach: false,
                borer: false,
                husk: false,
                murmuration: false,
                conditions: Some(Default::default()),
                lineup: None,
                city_seed: PROTOTYPE_SEED,
                location,
                task,
                team: None,
                district: ward.id,
                context: MissionContext {
                    district_owner: host.owner(ward.owner),
                    stance: Stance::Requested,
                },
                heat: 0,
                seed: 17,
            };
            let hash = sim::replay::state_hash(&plan.start());
            let result = orders::run(
                plan,
                plan.start(),
                orders::Strategy {
                    loud: true,
                    ..Default::default()
                },
                "policy=Aggressive",
            )?
            .and_then(|(r, _)| r.outcome);
            println!(
                "{area:?},{wing:?},{},{},{task:?},{hash},{}",
                location.key(),
                location.levels(),
                result.map_or_else(|| "Limit".into(), |o| format!("{o:?}"))
            );
        }
    }
    Ok(())
}
