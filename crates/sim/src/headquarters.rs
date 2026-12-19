//! Restoration happens on the campaign clock, including days spent in the field.
use std::collections::BTreeSet;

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
            Self::Laboratory => 90,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomStatus {
    Sealed(Room),
    Available,
    Restoring(u64),
    Open,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Headquarters {
    open: BTreeSet<Room>,
    work: Option<(Room, u64)>,
}

impl Headquarters {
    pub fn status(&self, room: Room, day: u64) -> RoomStatus {
        if self.open.contains(&room) {
            return RoomStatus::Open;
        }
        if let Some((target, end)) = self.work
            && target == room
        {
            return RoomStatus::Restoring(end.saturating_sub(day));
        }
        if let Some(required) = room.requires()
            && !self.open.contains(&required)
        {
            return RoomStatus::Sealed(required);
        }
        RoomStatus::Available
    }
    pub fn project(&self) -> Option<Room> {
        self.work.map(|(r, _)| r)
    }
    pub fn duration(&self, room: Room) -> u64 {
        if self.open.contains(&Room::Workshop) {
            room.days().saturating_sub(1).max(1)
        } else {
            room.days()
        }
    }
    pub(crate) fn start(&mut self, room: Room, day: u64) {
        self.work = Some((room, day.saturating_add(self.duration(room))));
    }
    pub(crate) fn advance(&mut self, day: u64) -> Option<Room> {
        let (room, end) = self.work?;
        if day < end {
            return None;
        }
        self.open.insert(room);
        self.work = None;
        Some(room)
    }
}
