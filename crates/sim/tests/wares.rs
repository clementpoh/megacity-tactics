//! What the Bureau starts with and what everything costs, pinned in one table (ADR 0022, 0058).
use sim::{
    equipment::{Item, Pouch},
    makers::{self, Maker},
};

/// One line for each item. Changing a price or a first stock changes one line here.
#[test]
fn golden_wares() {
    let first = |item: &Item| !matches!(item, Item::Belt(Pouch::Second, _));
    let rows = Item::all().filter(first).map(|item| {
        let word = |some: Option<String>| some.unwrap_or_else(|| "-".into());
        let ranges = [
            (item.is_open_range(), "open"),
            (item.is_for_friends(), "friends"),
            (item.is_secret(), "secret"),
        ];
        let named: Vec<_> = ranges.iter().filter(|(is, _)| *is).map(|r| r.1).collect();
        assert!(named.len() < 2, "{item:?}: {named:?}");
        let range = named.first().copied().unwrap_or("-");
        format!(
            "{:25} {:12} stock {:2} price {:3} range {:8} pattern {:12} invention {}",
            item.key(),
            word(makers::maker(item).map(|m| m.label().into())),
            word(item.stock().map(|n| n.to_string())),
            word(makers::price(item).map(|n| n.to_string())),
            range,
            word(item.pattern().map(|p| format!("{p:?}"))),
            word(item.invention().map(|p| format!("{p:?}"))),
        )
    });
    insta::assert_snapshot!(rows.collect::<Vec<_>>().join("\n"));
}

#[test]
fn both_belt_slots_hold_the_same_wares() {
    for item in Item::all() {
        let stored = item.stored();
        assert_eq!(makers::maker(item), makers::maker(stored), "{item:?}");
        assert_eq!(makers::price(item), makers::price(stored), "{item:?}");
        assert_eq!(item.stock(), stored.stock(), "{item:?}");
    }
}

/// A price needs someone outside the Bureau to pay, and stores that can run short.
#[test]
fn everything_with_a_price_has_a_seller_and_a_fixed_stock() {
    for item in Item::all().filter(|&item| makers::price(item).is_some()) {
        let maker = makers::maker(item);
        assert!(maker.is_some_and(|m| m != Maker::Bureau), "{item:?}");
        assert!(item.stock().is_some(), "{item:?}");
    }
}
