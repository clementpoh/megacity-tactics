//! Restoration happens on the campaign clock, including days spent in the field.
//!
//! Below the house the crew digs one level at a time (ADR 0033, digging
//! amendment). Most levels have bays the player fills with rooms; a few are
//! fixed story levels, and the last holds the sealed archive door.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Room {
    Quarters,
    Workshop,
    Laboratory,
    Containment,
}

impl Room {
    pub const ALL: [Self; 4] = [
        Self::Quarters,
        Self::Workshop,
        Self::Laboratory,
        Self::Containment,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Quarters => "Quarters",
            Self::Workshop => "Workshop",
            Self::Laboratory => "Laboratory",
            Self::Containment => "Containment",
        }
    }
    pub fn price(self) -> i32 {
        match self {
            Self::Quarters => 50,
            Self::Workshop => 70,
            Self::Laboratory => 60,
            Self::Containment => 110,
        }
    }
    pub fn days(self) -> u64 {
        match self {
            Self::Quarters | Self::Workshop => 1,
            Self::Laboratory | Self::Containment => 2,
        }
    }
    pub fn requires(self) -> Option<Self> {
        match self {
            Self::Quarters | Self::Workshop => None,
            Self::Laboratory => Some(Self::Quarters),
            Self::Containment => Some(Self::Laboratory),
        }
    }
}

/// What a dug level holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Bays the player fills with rooms.
    Bays,
    /// A founding-era records stack. Fixed; it holds no rooms.
    RecordsStack,
    /// The sealed archive door. Digging reaches it; research opens it.
    Archive,
}

/// The levels below the house, from the first dug level down. Placeholders.
pub const LEVELS: [Level; 4] = [
    Level::Bays,
    Level::RecordsStack,
    Level::Bays,
    Level::Archive,
];
/// Bays on each bay level.
pub const BAYS: u8 = 3;

/// Funding and days to dig a level, by depth from 1.
fn dig_cost(depth: u8) -> (i32, u64) {
    match depth {
        1 => (60, 1),
        2 => (90, 2),
        3 => (120, 2),
        _ => (150, 3),
    }
}

/// Days to repair a room that raiders wrecked.
pub const REPAIR_DAYS: u64 = 1;

/// One job for the office's single crew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Restore(Room),
    /// Dig the level at this depth.
    Dig(u8),
    /// Build a room in a bay.
    Build {
        depth: u8,
        bay: u8,
        room: Room,
    },
}

impl Order {
    /// Funding the order costs.
    pub fn price(self) -> i32 {
        match self {
            Self::Restore(room) | Self::Build { room, .. } => room.price(),
            Self::Dig(depth) => dig_cost(depth).0,
        }
    }
    fn days(self) -> u64 {
        match self {
            Self::Restore(room) | Self::Build { room, .. } => room.days(),
            Self::Dig(depth) => dig_cost(depth).1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomStatus {
    Sealed(Room),
    Available,
    Restoring(u64),
    Open,
    /// Closed by raiders until it is repaired.
    Wrecked,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Headquarters {
    open: BTreeSet<Room>,
    /// Restored rooms that raiders wrecked.
    wrecked: BTreeSet<Room>,
    work: Option<(Order, u64)>,
    /// Levels dug below the house.
    depth: u8,
    /// Rooms built in bays, by (depth, bay).
    bays: BTreeMap<(u8, u8), Room>,
}

impl Headquarters {
    pub fn status(&self, room: Room, day: u64) -> RoomStatus {
        if self.works(room) {
            return RoomStatus::Open;
        }
        if let Some((Order::Restore(target), end)) = self.work
            && target == room
        {
            return RoomStatus::Restoring(end.saturating_sub(day));
        }
        if self.wrecked(room) {
            return RoomStatus::Wrecked;
        }
        if let Some(required) = room.requires()
            && !self.open.contains(&required)
        {
            return RoomStatus::Sealed(required);
        }
        RoomStatus::Available
    }
    /// Whether a house room is restored and in use.
    fn works(&self, room: Room) -> bool {
        self.open.contains(&room) && !self.wrecked.contains(&room)
    }
    pub fn wrecked(&self, room: Room) -> bool {
        self.wrecked.contains(&room)
    }
    pub(crate) fn wreck(&mut self, room: Room) {
        if self.open.contains(&room) {
            self.wrecked.insert(room);
        }
    }
    /// Funding an order costs now. Repairing a wrecked room is half the price of restoring it.
    pub fn price(&self, order: Order) -> i32 {
        match order {
            Order::Restore(room) if self.wrecked(room) => room.price() / 2,
            _ => order.price(),
        }
    }
    /// The house room being restored, if that is the crew's job.
    pub fn project(&self) -> Option<Room> {
        match self.work {
            Some((Order::Restore(room), _)) => Some(room),
            _ => None,
        }
    }
    /// The crew's job and the days it still needs.
    pub fn order(&self, day: u64) -> Option<(Order, u64)> {
        self.work.map(|(o, end)| (o, end.saturating_sub(day)))
    }
    pub fn busy(&self) -> bool {
        self.work.is_some()
    }
    pub fn duration(&self, room: Room) -> u64 {
        self.days(Order::Restore(room))
    }
    /// Days an order takes. The workshop cuts two-day jobs and longer by one.
    pub fn days(&self, order: Order) -> u64 {
        if matches!(order, Order::Restore(room) if self.wrecked(room)) {
            return REPAIR_DAYS;
        }
        if self.works(Room::Workshop) {
            order.days().saturating_sub(1).max(1)
        } else {
            order.days()
        }
    }
    /// Levels dug below the house.
    pub fn depth(&self) -> u8 {
        self.depth
    }
    /// The next level to dig, if any is left.
    pub fn next_dig(&self) -> Option<Order> {
        (usize::from(self.depth) < LEVELS.len()).then(|| Order::Dig(self.depth.saturating_add(1)))
    }
    /// What the level at this depth (from 1) holds, once dug.
    pub fn level(&self, depth: u8) -> Option<Level> {
        if depth == 0 || depth > self.depth {
            return None;
        }
        LEVELS.get(usize::from(depth) - 1).copied()
    }
    /// Whether digging has reached the archive door.
    pub fn archive_reached(&self) -> bool {
        (1..=self.depth).any(|d| self.level(d) == Some(Level::Archive))
    }
    /// The room built in a bay.
    pub fn bay(&self, depth: u8, bay: u8) -> Option<Room> {
        self.bays.get(&(depth, bay)).copied()
    }
    /// The first empty bay on a dug bay level.
    pub fn free_bay(&self, depth: u8) -> Option<u8> {
        if self.level(depth) != Some(Level::Bays) {
            return None;
        }
        (0..BAYS).find(|b| !self.bays.contains_key(&(depth, *b)))
    }
    /// Rooms a bay on this level can take now: those already open in the house.
    pub fn buildable(&self, depth: u8) -> Vec<Room> {
        if self.free_bay(depth).is_none() {
            return Vec::new();
        }
        Room::ALL.into_iter().filter(|&r| self.works(r)).collect()
    }
    /// Open rooms of a kind: the house room plus finished bays. Wrecked cells still hold
    /// whoever is in them.
    pub fn count(&self, room: Room) -> u32 {
        let house =
            u32::from(self.works(room) || (room == Room::Containment && self.open.contains(&room)));
        let bays = self.bays.values().filter(|r| **r == room).count();
        house.saturating_add(u32::try_from(bays).unwrap_or(u32::MAX))
    }
    /// Whether the crew could take this order now, setting funding aside.
    pub fn allows(&self, order: Order, day: u64) -> bool {
        if self.busy() {
            return false;
        }
        match order {
            Order::Restore(room) => matches!(
                self.status(room, day),
                RoomStatus::Available | RoomStatus::Wrecked
            ),
            Order::Dig(depth) => self.next_dig() == Some(Order::Dig(depth)),
            Order::Build { depth, bay, room } => {
                self.free_bay(depth) == Some(bay) && self.buildable(depth).contains(&room)
            }
        }
    }
    pub(crate) fn start(&mut self, order: Order, day: u64) {
        self.work = Some((order, day.saturating_add(self.days(order))));
    }
    /// Whether more hands would finish the job sooner.
    pub(crate) fn can_hurry(&self, day: u64) -> bool {
        self.work
            .is_some_and(|(_, end)| end > day.saturating_add(1))
    }
    /// Finish the job under way overnight.
    pub(crate) fn hurry(&mut self, day: u64) {
        if let Some((_, end)) = &mut self.work {
            *end = (*end).min(day.saturating_add(1));
        }
    }
    pub(crate) fn advance(&mut self, day: u64) -> Option<Order> {
        let (order, end) = self.work?;
        if day < end {
            return None;
        }
        match order {
            Order::Restore(room) => {
                self.open.insert(room);
                self.wrecked.remove(&room);
            }
            Order::Dig(depth) => self.depth = self.depth.max(depth),
            Order::Build { depth, bay, room } => {
                self.bays.insert((depth, bay), room);
            }
        }
        self.work = None;
        Some(order)
    }
}
