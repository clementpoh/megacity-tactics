//! The Bureau's office as a battlefield. The same rooms as the cutaway in the city view, with
//! furniture picked by room, so a restored wing looks used and a boarded one does not.
use super::*;
use sim::{headquarters::Room, office::Bay};

pub(super) fn fitting(pos: GridPos, grid: &TileGrid, look: Look) -> Option<Fitting> {
    let bay = Bay::of(pos);
    let boarded = !sim::office::restored(grid, pos);
    let shade = match look {
        Look::Part(Shape::Low | Shape::Block | Shape::Slab, shade) => shade,
        _ => return None,
    };
    let site = match bay {
        Some(_) if boarded => Location::B42,
        Some(Bay::Infirmary | Bay::Wing(Room::Laboratory | Room::Containment)) => {
            Location::EAST_WARD
        }
        _ => Location::CONCOURSE,
    };
    let metal = shade == Shade::Wall;
    Some(match look {
        Look::Part(Shape::Slab, Shade::Floor | Shade::WoodFloor) if !grid.is_exit(pos) => {
            // The deck above a flight is its landing.
            Fitting::resolve(None, pos, grid, look).unwrap_or(Fitting::Floor(site))
        }
        Look::Part(Shape::Block, Shade::Glass) => Fitting::Furniture(WardGlass),
        Look::Part(Shape::Block, Shade::Wood) => Fitting::Furniture(Partition),
        Look::Part(Shape::Low, _) => Fitting::Furniture(match bay {
            None => Planter,
            Some(_) if boarded => Pallet,
            Some(Bay::Dispatch) if metal => Relay,
            Some(Bay::Dispatch) => Files,
            Some(Bay::Briefing) if metal => Fern,
            Some(Bay::Briefing) => Ledger,
            Some(Bay::Caretaker) if pos.y > 9 => Kitchen,
            Some(Bay::Caretaker) => Tea,
            Some(Bay::Infirmary) if metal || pos.y > 9 => Dispensary,
            Some(Bay::Infirmary) => Ward,
            Some(Bay::Evidence) if pos.y > 9 => Files,
            Some(Bay::Evidence) => Bonds,
            Some(Bay::Wing(Room::Quarters)) if metal => Ledger,
            Some(Bay::Wing(Room::Quarters)) => Cot,
            Some(Bay::Wing(Room::Workshop)) if pos.y > 9 => Machine,
            Some(Bay::Wing(Room::Workshop)) => ParcelTable,
            Some(Bay::Wing(Room::Laboratory)) if metal => Console,
            Some(Bay::Wing(Room::Laboratory)) => LaboratoryBench,
            Some(Bay::Wing(Room::Containment)) => Console,
        }),
        _ => return None,
    })
}
