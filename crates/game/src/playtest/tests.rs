//! Recordings and older layouts: what each keeps, and what an older version refuses.
use super::{versions::*, *};
use crate::battle_view::BattleSim;
use sim::{
    city::Changed,
    civilians::CivilianId,
    grid::{FactionId, GridPos},
    prototype_map::prototype_mission,
    turn::UnitId,
};

#[test]
fn coverage_and_independent_recordings_preserve_their_own_teams() {
    use sim::{city::ResponseRules, factions::Cooperation::*};
    let mut plan = sections().find(|(name, _)| *name == "pax").unwrap().1;
    for (version, response) in [
        (20, ResponseRules::Coverage),
        (
            VERSION,
            ResponseRules::Teams {
                visitor: Reserved,
                host: Open,
            },
        ),
        (
            VERSION,
            ResponseRules::Teams {
                visitor: Open,
                host: Reserved,
            },
        ),
    ] {
        plan.response = response;
        let start = plan.start();
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        assert_eq!(recorder.header.as_ref().unwrap().version, version);
        recorder.restart();
        let mut expected = start.clone();
        for _ in 0..12 {
            let order = Command::EndTurn;
            recorder.append(order);
            sim::replay::apply(&mut expected, &sim::replay::Command::Battle(order)).unwrap();
        }
        drop(recorder);
        let path = fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&expected));
        assert_eq!(
            actual.battle().unwrap().responders().len(),
            if version == 20 { 0 } else { 2 }
        );
    }
}

#[test]
fn a_recording_keeps_what_was_dropped_and_taken() {
    use sim::equipment::Item;
    for item in Item::all() {
        let take = Command::Take {
            unit: UnitId(1),
            at: GridPos { x: 1, y: 2, z: 0 },
            item,
        };
        let line = serde_json::to_string(&Entry(take)).unwrap();
        assert!(line.contains(item.key()), "{line}");
        let Entry(read) = serde_json::from_str(&line).unwrap();
        assert_eq!(read, take);
    }

    let (mut city, _) = sim::city::Campaign::prototype();
    let mut districts = city.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
    let plan = city.launch(district).unwrap();
    assert!(plan.salvage);
    let start = city.start_operation(plan);
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::new(dir.path().to_path_buf());
    recorder.set_mission(plan, &start);
    recorder.restart();
    // Leaving everyone behind costs their gear, which only this rule records.
    let mut expected = start;
    while expected.battle().unwrap().outcome().is_none() {
        let b = expected.battle().unwrap();
        let active = b.active().unwrap();
        let order = if b.unit(active).unwrap().side() == sim::battle::Side::Squad {
            Command::Abandon { unit: active }
        } else {
            Command::EndTurn
        };
        recorder.append(order);
        sim::replay::apply(&mut expected, &sim::replay::Command::Battle(order)).unwrap();
    }
    drop(recorder);
    let path = fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let gear = |s: &SimState| s.battle().unwrap().gear_report();
    assert!(gear(&expected).is_some());
    let actual = replay_file(&path).unwrap();
    assert_eq!(state_hash(&actual), state_hash(&expected));
    assert_eq!(gear(&actual), gear(&expected));

    // An older file never had the rule.
    let text = fs::read_to_string(&path).unwrap();
    let (header, log) = text.split_once('\n').unwrap();
    let mut header: serde_json::Value = serde_json::from_str(header).unwrap();
    assert_eq!(header["salvage"], true);
    assert_eq!(header["spread"], true);
    header["version"] = 34.into();
    // Nor could it name a backpack or a helmet.
    for agent in header["squad"].as_array_mut().unwrap() {
        let kit = agent.as_array_mut().unwrap().last_mut().unwrap();
        let kit = kit.as_array_mut().unwrap();
        assert_eq!(kit.pop().unwrap(), "standard-helmet");
        assert_eq!(kit.pop().unwrap(), "no-backpack");
    }
    fs::write(&path, format!("{header}\n{log}")).unwrap();
    assert!(replay_file(&path).is_err());
    header.as_object_mut().unwrap().remove("salvage");
    header.as_object_mut().unwrap().remove("spread");
    header.as_object_mut().unwrap().remove("talents");
    header.as_object_mut().unwrap().remove("reflexes");
    header.as_object_mut().unwrap().remove("streetcraft");
    header.as_object_mut().unwrap().remove("goods");
    header.as_object_mut().unwrap().remove("breach");
    header.as_object_mut().unwrap().remove("borer");
    header.as_object_mut().unwrap().remove("husk");
    header.as_object_mut().unwrap().remove("murmuration");
    header.as_object_mut().unwrap().remove("fieldcraft");
    let packed = MissionPlan {
        spread: false,
        goods: false,
        breach: false,
        borer: false,
        husk: false,
        murmuration: false,
        lineup: plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft),
        ..plan
    };
    header["start_hash"] = state_hash(&city.start_operation(packed)).into();
    header.as_object_mut().unwrap().remove("crew");
    fs::write(&path, format!("{header}\n{log}")).unwrap();
    assert_eq!(gear(&replay_file(&path).unwrap()), None);
}

#[test]
fn a_recording_keeps_the_patrols_signature_item() {
    use sim::issue::{Gifts, Grade, Issue, Signature};
    let (mut city, _) = sim::city::Campaign::prototype();
    let mut districts = city.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
    let mut plan = city.launch(district).unwrap();
    for item in Signature::ALL {
        plan.issue = Some(Issue {
            employer: sim::sites::CAISSON,
            grade: Grade::Full,
            gifts: Gifts::default(),
            signature: Some(item),
        });
        let start = city.start_operation(plan);
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().to_path_buf());
        recorder.set_mission(plan, &start);
        recorder.restart();
        recorder.append(Command::EndTurn);
        drop(recorder);
        let path = fs::read_dir(dir.path()).unwrap().next().unwrap();
        let path = path.unwrap().path();
        let mut expected = start;
        let _ = sim::replay::apply(
            &mut expected,
            &sim::replay::Command::Battle(Command::EndTurn),
        );
        let actual = replay_file(&path).unwrap();
        assert_eq!(state_hash(&actual), state_hash(&expected), "{item:?}");

        // An older file cannot name one, and nobody can make one up.
        let text = fs::read_to_string(&path).unwrap();
        let (header, log) = text.split_once('\n').unwrap();
        let header: serde_json::Value = serde_json::from_str(header).unwrap();
        assert_eq!(header["issue"]["signature"], item.key());
        let mut old = header.clone();
        old["version"] = 65.into();
        let mut unknown = header;
        unknown["issue"]["signature"] = "handbell".into();
        for altered in [old, unknown] {
            fs::write(&path, format!("{altered}\n{log}")).unwrap();
            assert!(replay_file(&path).is_err());
        }
    }
}

#[test]
fn a_recording_keeps_who_has_grafts() {
    use sim::soldiers::{FIELD_SIZE, Lineup, Soldier};
    let (mut city, _) = sim::city::Campaign::prototype();
    let mut districts = city.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
    let mut plan = city.launch(district).unwrap();
    let squad = plan.lineup.unwrap();
    let mut slots = [None; FIELD_SIZE];
    for (i, soldier) in squad.members().enumerate() {
        slots[i] = Some(Soldier {
            grafted: i == 1,
            ..soldier
        });
    }
    let kits = std::array::from_fn(|i| {
        let kit = squad.loadout(UnitId(i as u16 + 1));
        kit.unwrap_or_default()
    });
    plan.lineup = Some(Lineup::checked(slots).unwrap().with_loadouts(kits));
    let start = city.start_operation(plan);
    let grafted = |s: &SimState| {
        let units = s.battle().unwrap().units().filter(|u| u.grafted());
        units.map(|u| u.id()).collect::<Vec<_>>()
    };
    assert_eq!(grafted(&start), [UnitId(2)]);
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::new(dir.path().to_path_buf());
    recorder.set_mission(plan, &start);
    recorder.restart();
    drop(recorder);
    let mut files = fs::read_dir(dir.path()).unwrap();
    let path = files.next().unwrap().unwrap().path();
    let actual = replay_file(&path).unwrap();
    assert_eq!(state_hash(&actual), state_hash(&start));
    assert_eq!(grafted(&actual), [UnitId(2)]);

    let text = fs::read_to_string(&path).unwrap();
    let mut header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    header["version"] = 36.into();
    fs::write(&path, format!("{header}\n")).unwrap();
    assert!(replay_file(&path).is_err(), "older games had no grafts");
}

#[test]
fn a_recording_keeps_what_allies_arranged() {
    let (mut city, _) = sim::city::Campaign::prototype();
    let mut districts = city.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
    let mut plan = city.launch(district).unwrap();
    let plain = state_hash(&city.start_operation(plan));
    plan.aid = sim::city::Aid {
        officers: true,
        emptied: true,
        marked: true,
        dry: true,
        vatborn: true,
    };
    let start = city.start_operation(plan);
    assert_ne!(state_hash(&start), plain);
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::new(dir.path().to_path_buf());
    recorder.set_mission(plan, &start);
    recorder.restart();
    drop(recorder);
    let mut files = fs::read_dir(dir.path()).unwrap();
    let path = files.next().unwrap().unwrap().path();
    let actual = replay_file(&path).unwrap();
    assert_eq!(state_hash(&actual), state_hash(&start));

    let text = fs::read_to_string(&path).unwrap();
    let mut header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    // Alliances came first, and the Vatborn on loan long after.
    for older in [52, LAST_SECRETS - 1] {
        header["version"] = older.into();
        fs::write(&path, format!("{header}\n")).unwrap();
        assert!(replay_file(&path).is_err(), "{older}");
    }
}

#[test]
fn a_recording_keeps_credit_towards_reflex() {
    use sim::soldiers::{FIELD_SIZE, Lineup, Soldier};
    let (mut city, _) = sim::city::Campaign::prototype();
    let mut districts = city.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
    let mut plan = city.launch(district).unwrap();
    let squad = plan.lineup.unwrap();
    let mut slots = [None; FIELD_SIZE];
    for (i, soldier) in squad.members().enumerate() {
        slots[i] = Some(Soldier {
            reflex_credit: i as u8 % 3,
            ..soldier
        });
    }
    let kits = std::array::from_fn(|i| squad.loadout(UnitId(i as u16 + 1)).unwrap_or_default());
    plan.lineup = Some(Lineup::checked(slots).unwrap().with_loadouts(kits));
    let start = city.start_operation(plan);
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::new(dir.path().to_path_buf());
    recorder.set_mission(plan, &start);
    recorder.restart();
    drop(recorder);
    let mut files = fs::read_dir(dir.path()).unwrap();
    let path = files.next().unwrap().unwrap().path();
    let actual = replay_file(&path).unwrap();
    assert_eq!(state_hash(&actual), state_hash(&start));
    let credit = |id| actual.battle()?.unit(UnitId(id))?.soldier();
    assert_eq!(credit(3).unwrap().reflex_credit, 2);

    let text = fs::read_to_string(&path).unwrap();
    let header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    let mut old = header.clone();
    old["version"] = 55.into();
    fs::write(&path, format!("{old}\n")).unwrap();
    assert!(replay_file(&path).is_err(), "older games had no credit");
    let mut wrong = header;
    wrong["reflexes"][0] = 3.into();
    fs::write(&path, format!("{wrong}\n")).unwrap();
    assert!(replay_file(&path).is_err(), "three deeds make a point");
}

/// Version 44 counted deeds towards the first seven knacks only, and 45 and 46 towards fourteen.
#[test]
fn a_recording_keeps_the_later_sets_of_knacks() {
    use sim::soldiers::{FIELD_SIZE, Knack, Knacks, Lineup, Soldier};
    let (mut city, _) = sim::city::Campaign::prototype();
    let mut districts = city.districts().iter().map(|d| d.id);
    let district = districts.find(|&d| city.incident(d).is_some()).unwrap();
    let mut plan = city.launch(district).unwrap();
    let squad = plan.lineup.unwrap();
    let mut counts = [0; Knack::ALL.len()];
    counts[..14].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 2, 5, 0, 0]);
    counts[Knack::BorrowedEyes as usize] = 3;
    counts[Knack::Judo as usize] = 1;
    counts[Knack::Plumber as usize] = 3;
    let steady = Knacks::checked(counts).unwrap();
    let mut slots = [None; FIELD_SIZE];
    for (i, soldier) in squad.members().enumerate() {
        let knacks = if i == 1 { steady } else { soldier.knacks };
        slots[i] = Some(Soldier { knacks, ..soldier });
    }
    let kits = std::array::from_fn(|i| {
        let kit = squad.loadout(UnitId(i as u16 + 1));
        kit.unwrap_or_default()
    });
    let mut pairs = [0; 15];
    pairs[0] = 1;
    plan.lineup = Some(
        Lineup::checked(slots)
            .unwrap()
            .with_loadouts(kits)
            .with_pairs(pairs)
            .unwrap(),
    );
    let start = city.start_operation(plan);
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::new(dir.path().to_path_buf());
    recorder.set_mission(plan, &start);
    recorder.restart();
    drop(recorder);
    let mut files = fs::read_dir(dir.path()).unwrap();
    let path = files.next().unwrap().unwrap().path();
    let actual = replay_file(&path).unwrap();
    assert_eq!(state_hash(&actual), state_hash(&start));
    let agent = actual.battle().unwrap().unit(UnitId(2)).unwrap();
    assert_eq!(agent.soldier().unwrap().knacks, steady);
    assert!(steady.has(Knack::Steady) && steady.has(Knack::BorrowedEyes));
    assert!(steady.has(Knack::Plumber));
    assert!(
        actual
            .battle()
            .unwrap()
            .paired(UnitId(2), UnitId(1), Knack::Leapfrog)
    );

    let text = fs::read_to_string(&path).unwrap();
    let header: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
    let mut veteran_slots = slots;
    let mut two = counts;
    two[Knack::HeatSense as usize] = Knack::HeatSense.threshold();
    veteran_slots[1].as_mut().unwrap().knacks = Knacks::checked_for_service(two, true).unwrap();
    veteran_slots[1].as_mut().unwrap().endurance = sim::ap::Endurance::checked(11).unwrap();
    let mut veteran_plan = plan;
    veteran_plan.lineup = Lineup::checked(veteran_slots)
        .unwrap()
        .with_loadouts(kits)
        .with_pairs(pairs);
    let veteran_start = city.start_operation(veteran_plan);
    let veteran_dir = tempfile::tempdir().unwrap();
    let mut capture = Recorder::new(veteran_dir.path().to_path_buf());
    capture.set_mission(veteran_plan, &veteran_start);
    capture.restart();
    drop(capture);
    let file = fs::read_dir(veteran_dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let restored = replay_file(&file).unwrap();
    assert_eq!(state_hash(&restored), state_hash(&veteran_start));
    assert_eq!(
        restored
            .battle()
            .unwrap()
            .unit(UnitId(2))
            .unwrap()
            .soldier()
            .unwrap()
            .knacks
            .uncanny(),
        2
    );
    let mut bad: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let mut old = bad.clone();
    assert_eq!(
        restored
            .battle()
            .unwrap()
            .unit(UnitId(2))
            .unwrap()
            .endurance()
            .recovery(),
        5
    );
    for entries in [vec![(2, 12)], vec![(1, 3)], vec![(2, 11), (2, 11)]] {
        let mut invalid = bad.clone();
        invalid["endurance"] = serde_json::json!(entries);
        fs::write(&file, format!("{invalid}\n")).unwrap();
        assert!(replay_file(&file).is_err());
    }
    for ids in [vec![], vec![2, 2], vec![2, 99]] {
        bad["veterans"] = serde_json::json!(ids);
        fs::write(&file, format!("{bad}\n")).unwrap();
        assert!(replay_file(&file).is_err());
    }

    let mut previous = veteran_plan;
    previous.lineup = previous.lineup.map(Lineup::pre_uncanny_deeds);
    let before = city.start_operation(previous);
    for version in VETERANS..UNCANNY_DEEDS {
        old["version"] = version.into();
        old["start_hash"] = state_hash(&before).into();
        fs::write(&path, format!("{old}\n")).unwrap();
        assert_eq!(
            state_hash(&replay_file(&path).unwrap()),
            state_hash(&before)
        );
    }
    old["version"] = VERSION.into();
    old["legacy_uncanny"] = true.into();
    fs::write(&path, format!("{old}\n")).unwrap();
    assert_eq!(
        state_hash(&replay_file(&path).unwrap()),
        state_hash(&before)
    );

    let mut fixed = header.clone();
    fixed["version"] = 56.into();
    let mut previous_plan = plan;
    previous_plan.lineup = plan.lineup.and_then(Lineup::pre_veterans);
    let original = city.start_operation(previous_plan);
    fixed["start_hash"] = state_hash(&original).into();
    fs::write(&path, format!("{fixed}\n")).unwrap();
    assert_eq!(
        state_hash(&replay_file(&path).unwrap()),
        state_hash(&original)
    );

    // Helmets came later than each of these older versions.
    let mut bare = header.clone();
    for agent in bare["squad"].as_array_mut().unwrap() {
        let kit = agent.as_array_mut().unwrap().last_mut().unwrap();
        let helmet = kit.as_array_mut().unwrap().pop();
        assert_eq!(helmet.unwrap(), "standard-helmet");
    }
    let mut legacy = bare.clone();
    legacy["version"] = 50.into();
    fs::write(&path, format!("{legacy}\n")).unwrap();
    assert!(replay_file(&path).is_err());
    legacy.as_object_mut().unwrap().remove("talents");
    legacy.as_object_mut().unwrap().remove("reflexes");
    counts[Knack::Plumber as usize] = 0;
    slots[1].as_mut().unwrap().knacks = Knacks::checked(counts).unwrap();
    plan.lineup = Lineup::checked(slots)
        .unwrap()
        .with_loadouts(kits)
        .pre_talents();
    legacy["start_hash"] = state_hash(&city.start_operation(plan)).into();
    fs::write(&path, format!("{legacy}\n")).unwrap();
    let previous = replay_file(&path).unwrap();
    let battle = previous.battle().unwrap();
    assert!(!battle.paired(UnitId(1), UnitId(2), Knack::Leapfrog));
    let legacy_knacks = battle.unit(UnitId(2)).unwrap().soldier().unwrap().knacks;
    assert!(legacy_knacks.has(Knack::BorrowedEyes));
    assert!(!legacy_knacks.has(Knack::Plumber));

    let mut old = bare.clone();
    old["version"] = 44.into();
    let mut prior = bare;
    prior["version"] = 46.into();
    let mut third = header.clone();
    third.as_object_mut().unwrap().remove("talents");
    third.as_object_mut().unwrap().remove("reflexes");
    third.as_object_mut().unwrap().remove("streetcraft");
    third.as_object_mut().unwrap().remove("goods");
    third.as_object_mut().unwrap().remove("breach");
    third.as_object_mut().unwrap().remove("borer");
    third.as_object_mut().unwrap().remove("husk");
    third.as_object_mut().unwrap().remove("murmuration");
    let mut short = header.clone();
    short["fieldcraft"].as_array_mut().unwrap().pop();
    let mut lost = header;
    lost.as_object_mut().unwrap().remove("talents");
    lost.as_object_mut().unwrap().remove("reflexes");
    lost.as_object_mut().unwrap().remove("streetcraft");
    lost.as_object_mut().unwrap().remove("goods");
    lost.as_object_mut().unwrap().remove("breach");
    lost.as_object_mut().unwrap().remove("borer");
    lost.as_object_mut().unwrap().remove("husk");
    lost.as_object_mut().unwrap().remove("murmuration");
    lost.as_object_mut().unwrap().remove("fieldcraft");
    for altered in [old, prior, third, short, lost] {
        fs::write(&path, format!("{altered}\n")).unwrap();
        assert!(replay_file(&path).is_err());
    }
}

#[test]
fn a_recording_keeps_the_employers_kit() {
    let mut plan = sections().find(|(name, _)| *name == "patrol").unwrap().1;
    let shared = [sim::projects::Project::BulwarkPlate];
    let plain = state_hash(&plan.start());
    plan.issue.as_mut().unwrap().gifts = sim::issue::Gifts::of(shared);
    assert_ne!(state_hash(&plan.start()), plain);
    let start = plan.start();
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::new(dir.path().to_path_buf());
    recorder.set_mission(plan, &start);
    recorder.restart();
    recorder.append(Command::EndTurn);
    drop(recorder);
    let path = fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut expected = start;
    sim::replay::apply(
        &mut expected,
        &sim::replay::Command::Battle(Command::EndTurn),
    )
    .unwrap();
    let actual = replay_file(&path).unwrap();
    assert_eq!(state_hash(&actual), state_hash(&expected));
    assert_eq!(actual.battle().unwrap().issue(), plan.issue);
    assert_eq!(actual.battle().unwrap().crew(), plan.crew);
    assert!(plan.crew.is_some());

    // An older file cannot name a kit, and nobody else can hand one out.
    let text = fs::read_to_string(&path).unwrap();
    let (header, log) = text.split_once('\n').unwrap();
    let header: serde_json::Value = serde_json::from_str(header).unwrap();
    for (field, value) in [
        ("version", serde_json::json!(31)),
        ("version", serde_json::json!(35)),
        // Nothing could be shared before this version.
        ("version", serde_json::json!(38)),
        (
            "issue",
            serde_json::json!({"employer": 7, "grade": "full", "gifts": ["S99"]}),
        ),
        ("crew", serde_json::json!("pax")),
        (
            "issue",
            serde_json::json!({"employer": 200, "grade": "full"}),
        ),
    ] {
        let mut altered = header.clone();
        altered[field] = value;
        fs::write(&path, format!("{altered}\n{log}")).unwrap();
        assert!(replay_file(&path).is_err(), "{field}");
    }
}

#[test]
fn old_attempts_keep_water_bound_silt_after_a_resave() {
    let plan = sections().next().unwrap().1;
    let current = Layout::capture(plan.city_seed, &plan.start());
    let mut json = serde_json::to_value(&current).unwrap();
    assert!(current.start(plan).amphibious_silt());
    json.as_object_mut().unwrap().remove("amphibious_silt");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    assert!(!restored.amphibious_silt());
    assert!(
        !Layout::capture(plan.city_seed, &restored)
            .start(plan)
            .amphibious_silt()
    );
}
#[test]
fn attempts_from_before_cover_keep_unarmed_patrols() {
    let plan = sections().next().unwrap().1;
    let armed = |s: &SimState| {
        s.battle()
            .unwrap()
            .units()
            .any(|u| u.side() == sim::battle::Side::Enemy && u.weapon().is_some())
    };
    let current = Layout::capture(plan.city_seed, &plan.start());
    assert!(armed(&current.start(plan)));
    let mut json = serde_json::to_value(&current).unwrap();
    json.as_object_mut().unwrap().remove("uses_cover");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    assert!(!armed(&restored));
    assert!(!restored.battle().unwrap().uses_cover());
    // Saving the attempt again keeps the rules it started with.
    assert!(old == Layout::capture(plan.city_seed, &restored));
}
#[test]
fn attempts_from_before_unrest_keep_their_crowd_rules() {
    let plan = sections().next().unwrap().1;
    let current = Layout::capture(plan.city_seed, &plan.start());
    assert!(current.start(plan).battle().unwrap().counts_unrest());
    let mut json = serde_json::to_value(&current).unwrap();
    json.as_object_mut().unwrap().remove("counts_unrest");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    let battle = restored.battle().unwrap();
    assert!(!battle.counts_unrest());
    // The rules from the day before still apply to it.
    assert!(battle.uses_cover());
    assert!(old == Layout::capture(plan.city_seed, &restored));
    assert_ne!(state_hash(&restored), state_hash(&plan.start()));
}
/// What an attempt recorded before the sprinkler controls and oil shut-offs were fitted.
fn without_spills(mut json: serde_json::Value, plan: MissionPlan) -> serde_json::Value {
    let dry = Layout::capture(plan.city_seed, &plan.start().without_spills());
    let layout = json.as_object_mut().unwrap();
    layout.remove("spills");
    layout["fixtures"] = serde_json::to_value(dry.fixtures).unwrap();
    json
}
#[test]
fn attempts_from_before_collapse_keep_their_sturdy_map() {
    use sim::grid::{Material, PartKind};
    for plan in areas() {
        let start = plan.start();
        let current = Layout::capture(plan.city_seed, &start);
        assert_eq!(state_hash(&current.start(plan)), state_hash(&start));
        let mut json = serde_json::to_value(&current).unwrap();
        json.as_object_mut().unwrap().remove("collapses");
        let json = without_spills(json, plan);
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        assert!(!restored.grid().collapses());
        assert!(restored.grid().iter().all(|(_, part)| {
            part.is_none_or(|p| {
                p.kind != PartKind::Wall || p.material != Material::Glass || p.hp == 20
            })
        }));
        assert!(old == Layout::capture(plan.city_seed, &restored));
        assert_ne!(state_hash(&restored), state_hash(&start));
    }
}
#[test]
fn attempts_from_before_spills_keep_their_dry_map() {
    let mut fitted = 0;
    for plan in areas() {
        let start = plan.start();
        let current = Layout::capture(plan.city_seed, &start);
        assert_eq!(state_hash(&current.start(plan)), state_hash(&start));
        let json = serde_json::to_value(&current).unwrap();
        let json = without_spills(json, plan);
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = old.start(plan);
        assert!(!restored.grid().spills() && restored.grid().collapses());
        assert!(old == Layout::capture(plan.city_seed, &restored));
        assert_ne!(state_hash(&restored), state_hash(&start));
        let parts = |s: &SimState| s.grid().fixtures().len();
        fitted += usize::from(parts(&start) > parts(&restored));
    }
    assert!(fitted > 10, "{fitted}");
}
#[test]
fn attempts_from_before_lighter_blows_keep_the_old_damage() {
    let plan = sections().next().unwrap().1;
    let current = Layout::capture(plan.city_seed, &plan.start());
    assert!(current.start(plan).battle().unwrap().lighter_blows());
    let mut json = serde_json::to_value(&current).unwrap();
    json.as_object_mut().unwrap().remove("lighter_blows");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    assert!(!restored.battle().unwrap().lighter_blows());
    assert!(old == Layout::capture(plan.city_seed, &restored));
}

#[test]
fn attempts_from_before_exit_queues_keep_their_crowd_rules() {
    let plan = sections().next().unwrap().1;
    let current = Layout::capture(plan.city_seed, &plan.start());
    assert!(current.start(plan).battle().unwrap().queues_at_exits());
    let mut json = serde_json::to_value(&current).unwrap();
    json.as_object_mut().unwrap().remove("queues_at_exits");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    let battle = restored.battle().unwrap();
    assert!(!battle.queues_at_exits());
    // The rules from the day before still apply to it.
    assert!(battle.counts_unrest());
    assert!(old == Layout::capture(plan.city_seed, &restored));
    assert_ne!(state_hash(&restored), state_hash(&plan.start()));
}
#[test]
fn orchard_attempts_from_before_the_shared_crowd_rules_keep_theirs() {
    for study in [Study::Orchard, Study::OrchardSearch, Study::Founders] {
        let start = study.start();
        let battle = start.battle().unwrap();
        assert!(start.persistent_exits() && battle.uses_cover() && battle.counts_unrest());
        let mut json = serde_json::to_value(Layout::capture(0, &start)).unwrap();
        for key in [
            "persistent_exits",
            "uses_cover",
            "counts_unrest",
            "queues_at_exits",
        ] {
            json.as_object_mut().unwrap().remove(key);
        }
        let old: Layout = serde_json::from_value(json).unwrap();
        let restored = study.replay(&old, Party::Four);
        let battle = restored.battle().unwrap();
        assert!(!restored.persistent_exits());
        assert!(!battle.uses_cover() && !battle.counts_unrest());
        assert!(!battle.queues_at_exits());
        assert!(old == Layout::capture(0, &restored));
    }
}
#[test]
fn attempts_from_before_even_rescue_keep_their_fire_and_reach_rules() {
    let plan = sections().next().unwrap().1;
    let current = Layout::capture(plan.city_seed, &plan.start());
    assert!(current.start(plan).battle().unwrap().even_rescue());
    let mut json = serde_json::to_value(&current).unwrap();
    json.as_object_mut().unwrap().remove("even_rescue");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    let battle = restored.battle().unwrap();
    assert!(!battle.even_rescue());
    // The rules from the day before still apply to it.
    assert!(battle.counts_unrest());
    assert!(old == Layout::capture(plan.city_seed, &restored));
    assert_ne!(state_hash(&restored), state_hash(&plan.start()));
}
#[test]
fn attempts_from_before_deliberate_area_keep_accidental_blast_harm() {
    let plan = sections().next().unwrap().1;
    let current = Layout::capture(plan.city_seed, &plan.start());
    assert!(current.start(plan).battle().unwrap().deliberate_area());
    let mut json = serde_json::to_value(&current).unwrap();
    json.as_object_mut().unwrap().remove("deliberate_area");
    let old: Layout = serde_json::from_value(json).unwrap();
    let restored = old.start(plan);
    let battle = restored.battle().unwrap();
    assert!(!battle.deliberate_area());
    assert!(battle.even_rescue());
    assert!(old == Layout::capture(plan.city_seed, &restored));
    assert_ne!(state_hash(&restored), state_hash(&plan.start()));
}
#[test]
fn searches_recorded_with_an_open_lift_keep_it() {
    let hash = |l: &Layout, study: Study| state_hash(&study.replay(l, Party::Six));
    use sim::orchard::{campaign_search, search, unguarded_campaign_search, unguarded_search};
    for (study, bare, current) in [
        (Study::OrchardSearch, unguarded_search(), search(Party::Six)),
        (
            Study::Founders,
            unguarded_campaign_search(),
            campaign_search(Party::Six),
        ),
    ] {
        let bare = bare.with_extraction(None);
        let old = Layout::capture(0, &bare);
        // Files from before the fix have no such field.
        let json = serde_json::to_value(&old).unwrap();
        assert!(json.get("lift_shutters").is_none());
        assert_eq!(hash(&old, study), state_hash(&bare));
        let current = current.with_extraction(None);
        let new = Layout::capture(0, &current);
        assert!(new.lift_shutters);
        assert_eq!(hash(&new, study), state_hash(&current));
        assert_ne!(state_hash(&bare), state_hash(&current));
    }
    // The working lift in the introduction was never closed.
    assert!(!Layout::capture(0, &sim::orchard::mission(Party::Four)).lift_shutters);
}
#[test]
fn recordings_from_before_the_changed_worker_keep_tomas() {
    let replayed = |record: &dyn Fn(&mut Recorder), old: bool| {
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::new(dir.path().into());
        record(&mut recorder);
        let header = recorder.header.as_mut().unwrap();
        if old {
            header.version = CHANGED - 1;
        }
        let text = serde_json::to_string(header).unwrap();
        recorder.restart();
        let file = fs::read_dir(dir.path()).unwrap().next().unwrap().unwrap();
        (text, replay_file(&file.path()).map(|s| state_hash(&s)))
    };
    // The search has five agents in old files and four in new ones.
    for (party, site) in [
        (Party::Six, "\"orchard-founders\""),
        (Party::Four, "\"orchard-four-founders\""),
    ] {
        let start = sim::orchard::campaign_search(party).with_extraction(None);
        let record = |r: &mut Recorder| r.set_study(Study::Founders, party, &start);
        let (text, hash) = replayed(&record, party == Party::Six);
        assert!(text.contains(site));
        assert_eq!(hash.unwrap(), state_hash(&start));
        // A file that claims the new party under the old version is refused.
        assert_eq!(replayed(&record, true).1.is_ok(), party == Party::Six);
    }
    for mut plan in [two_taps(), third_shift()] {
        // Neither file version counted the second set of knacks.
        plan.lineup = plan.lineup.and_then(sim::soldiers::Lineup::pre_fieldcraft);
        for who in [Changed::Tomas, Changed::Silva, Changed::Yip, Changed::Bell] {
            plan.changed = who;
            let start = plan.start().with_extraction(None);
            let record = |r: &mut Recorder| r.set_mission(plan, &start);
            let old = who == Changed::Tomas;
            let (text, hash) = replayed(&record, old);
            assert_eq!(text.contains("\"changed\""), !old);
            assert_eq!(hash.unwrap(), state_hash(&start));
            assert_eq!(replayed(&record, true).1.is_ok(), old);
        }
    }
}
#[test]
fn layout_version_selects_the_original_grid_for_replay() {
    let plan = sections().next().unwrap().1;
    let legacy = plan.start_legacy();
    let new = plan.start();
    assert_ne!(state_hash(&legacy), state_hash(&new));
    for (version, initial) in [(1, legacy), (2, plan.start_layout_two()), (3, new)] {
        let layout = Layout::capture(plan.city_seed, &initial);
        assert_eq!(layout.version, version);
        let bytes = serde_json::to_vec(&layout).unwrap();
        let restored: Layout = serde_json::from_slice(&bytes).unwrap();
        let rebuilt = restored.start(plan);
        assert_eq!(state_hash(&rebuilt), state_hash(&initial));
        assert_eq!(rebuilt.grid().fitted(), version >= 2);
    }
}
/// The Bureau's current issue would give these a vest and no baton (ADR 0024).
#[test]
fn standalone_trials_keep_the_old_issue_and_older_recordings_replay() {
    use sim::battle::{ATTACK_DAMAGE, Side};
    let current = sim::city::Campaign::prototype().0.roster().lineup(1);
    for plan in [two_taps(), third_shift(), early_ward()] {
        let start = plan.start();
        let site = plan.location.key();
        let squad = || {
            let units = start.battle().unwrap().units();
            units.filter(|u| u.side() == Side::Squad)
        };
        assert!(squad().count() > 0, "{site}");
        for u in squad() {
            assert_eq!((u.loadout(), u.armour()), (None, 0), "{site}");
            assert_eq!(u.weapon(), Some(sim::ranged::CARBINE), "{site}");
            assert_eq!(u.melee_damage(), ATTACK_DAMAGE, "{site}");
            assert!(!u.unarmed() && u.has_baton(), "{site}");
        }
        // For a while these started with the current issue, and wrote it down.
        let vested = MissionPlan {
            lineup: current,
            ..plan
        };
        assert_ne!(state_hash(&vested.start()), state_hash(&start), "{site}");
        for plan in [plan, vested] {
            let dir = tempfile::tempdir().unwrap();
            let mut game = BattleSim::new(prototype_mission(FactionId(2), 0, 1));
            game.record_to(dir.path().to_path_buf());
            game.launch(plan);
            for _ in 0..12 {
                game.send(Command::EndTurn);
            }
            let expected = game.state().clone();
            drop(game);
            let mut files = fs::read_dir(dir.path()).unwrap();
            let actual = replay_file(&files.next().unwrap().unwrap().path()).unwrap();
            assert_eq!(state_hash(&actual), state_hash(&expected), "{site}");
        }
    }
}

#[test]
fn original_and_new_shots_round_trip_in_one_journal() {
    let old: Entry = serde_json::from_str(r#"{"shoot":{"unit":1,"target":13}}"#).unwrap();
    let unit = UnitId(1);
    let target = UnitId(13);
    assert_eq!(old.0, Command::LegacyShoot { unit, target });
    for command in [
        old.0,
        Command::PullCivilian {
            unit,
            civilian: CivilianId(1),
        },
        Command::CarryCivilian {
            unit,
            civilian: CivilianId(1),
        },
        Command::SetDownCivilian {
            unit,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::StabiliseCivilian {
            unit,
            civilian: CivilianId(1),
        },
        Command::Shove {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Drop {
            unit,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::ShootRail {
            unit,
            deck: sim::prototype_map::WATER_MAIN_AT,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::BreakRail {
            unit,
            deck: sim::prototype_map::WATER_MAIN_AT,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::TerrainShot {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Subdue { unit, target },
        Command::Stim { unit, target },
        Command::Heal { unit, target },
        Command::HealCivilian {
            unit,
            civilian: CivilianId(1),
        },
        Command::Restrain { unit, target },
        Command::DelayAfter {
            unit,
            after: target,
        },
        Command::Swap { unit, target },
        Command::Judo {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Climb {
            unit,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Swoop {
            unit,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Shelter {
            unit,
            civilian: CivilianId(1),
        },
        Command::LeadPress {
            unit,
            civilian: CivilianId(1),
        },
        Command::Talent {
            unit,
            knack: sim::soldiers::Knack::TrafficWarden,
            at: sim::prototype_map::WATER_MAIN_AT,
            choice: 2,
        },
        Command::Toss {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
            item: sim::equipment::Belt::FlashCanister,
        },
        Command::Hail { unit },
        Command::Reload { unit },
        Command::Dose { unit },
        Command::Gag {
            unit,
            civilian: CivilianId(1),
        },
        Command::PlaceShaped {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Fly {
            unit,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::ShootDrone {
            unit: target,
            owner: unit,
        },
        Command::Chalk {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Stun { unit },
        Command::TurnKey {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
            flow: sim::grid::Flow::Drain,
        },
        Command::PlaceKeystone {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
            storey: sim::grid::Storey::Below,
        },
        Command::Seal {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Project {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::PlayLitany { unit },
        Command::PlaceHomeCharge {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Cut {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::Leap {
            unit,
            to: sim::prototype_map::WATER_MAIN_AT,
        },
        Command::SubdueCivilian {
            unit,
            civilian: CivilianId(1),
        },
        Command::RestrainCivilian {
            unit,
            civilian: CivilianId(1),
        },
        Command::QuickShot { unit, target },
        Command::AimedShot { unit, target },
        Command::SidearmShot { unit, target },
        Command::Watch { unit },
        Command::Kneel { unit },
        Command::Stand { unit },
        Command::Shoot { unit, target },
        Command::ShootPart {
            unit,
            at: sim::prototype_map::WATER_MAIN_AT,
        },
    ] {
        let bytes = serde_json::to_vec(&Entry(command)).unwrap();
        assert_eq!(serde_json::from_slice::<Entry>(&bytes).unwrap().0, command);
    }
}
