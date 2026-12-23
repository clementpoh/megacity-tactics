#![allow(clippy::expect_used)]
//! Digging below the house (ADR 0033, digging amendment).
use sim::{
    city::{Campaign, CityError, CityEvent},
    headquarters::{BAYS, LEVELS, Level, Order, Room::*},
};

/// Wait out the crew's job, then for grants until `price` is affordable.
fn finish_and_save(c: &mut Campaign, price: i32) -> Vec<CityEvent> {
    let mut news = Vec::new();
    while c.headquarters().busy() || c.funding() < price {
        news.extend(c.wait().expect("a quiet day"));
    }
    news
}

#[test]
fn digging_reaches_the_archive_through_chosen_bays_and_a_records_stack() {
    let (mut c, _) = Campaign::prototype();
    assert_eq!(c.headquarters().depth(), 0);
    assert_eq!(c.headquarters().next_dig(), Some(Order::Dig(1)));

    // Nothing is dug yet, so there are no bays to build in.
    let before = c.clone();
    assert_eq!(c.build(1, Quarters), Err(CityError::RoomUnavailable));
    assert_eq!(c, before);

    // One crew: a dig waits behind a restoration and the other way round.
    c.restore(Workshop).expect("restore");
    assert_eq!(c.dig(), Err(CityError::CrewBusy));
    finish_and_save(&mut c, Order::Dig(1).price());
    let funds = c.funding();
    c.dig().expect("dig the first level");
    assert_eq!(c.funding(), funds - Order::Dig(1).price());
    assert_eq!(c.restore(Quarters), Err(CityError::CrewBusy));
    let news = finish_and_save(&mut c, Workshop.price());
    assert!(news.contains(&CityEvent::LevelDug(1)));
    assert_eq!(c.headquarters().level(1), Some(Level::Bays));

    // A bay takes only rooms already open in the house.
    assert_eq!(c.headquarters().buildable(1), vec![Workshop]);
    assert_eq!(c.build(1, Containment), Err(CityError::RoomUnavailable));
    c.build(1, Workshop).expect("a second workshop");
    let news = finish_and_save(&mut c, 0);
    assert!(news.contains(&CityEvent::BayBuilt {
        depth: 1,
        room: Workshop
    }));
    assert_eq!(c.headquarters().bay(1, 0), Some(Workshop));
    assert_eq!(c.headquarters().free_bay(1), Some(1));
    assert_eq!(c.headquarters().count(Workshop), 2);

    // Dig to the bottom. The records stack holds no rooms; the archive door ends the dig.
    for depth in 2..=u8::try_from(LEVELS.len()).expect("few levels") {
        finish_and_save(&mut c, Order::Dig(depth).price());
        c.dig().expect("dig deeper");
        assert!(finish_and_save(&mut c, 0).contains(&CityEvent::LevelDug(depth)));
    }
    assert_eq!(c.headquarters().level(2), Some(Level::RecordsStack));
    assert_eq!(c.build(2, Workshop), Err(CityError::RoomUnavailable));
    assert!(c.headquarters().archive_reached());
    assert_eq!(c.headquarters().next_dig(), None);
    let bottom = c.clone();
    assert_eq!(c.dig(), Err(CityError::RoomUnavailable));
    assert_eq!(c, bottom);
}

#[test]
fn every_containment_room_adds_the_same_places() {
    let (mut c, _) = Campaign::prototype();
    assert_eq!(c.containment(), (0, 0));
    for room in [Quarters, Laboratory, Containment] {
        finish_and_save(&mut c, room.price());
        c.restore(room).expect("restore");
    }
    finish_and_save(&mut c, Order::Dig(1).price());
    let house = c.containment().1;
    assert!(house > 0);
    c.dig().expect("dig");
    for bay in 0..BAYS {
        finish_and_save(&mut c, Containment.price());
        c.build(1, Containment).expect("another containment");
        finish_and_save(&mut c, 0);
        assert_eq!(c.containment().1, house * (u32::from(bay) + 2));
    }
    assert_eq!(c.headquarters().free_bay(1), None);
    assert_eq!(c.build(1, Containment), Err(CityError::RoomUnavailable));
}
