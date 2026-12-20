//! Keyboard navigation and pointer actions share the same read-only choices.
//! The cursor is independent of the OS pointer and never uncovers terrain.
use super::*;
use crate::battle_view::targeting;
use sim::grid::GridPos;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::battle_view) struct Cursor {
    at: GridPos,
    previous: GridPos,
    revision: (u64, u64),
}

pub(super) const MODES: [(Bind, ShotMode); 3] = [
    (Bind::Quick, ShotMode::Quick),
    (Bind::Standard, ShotMode::Standard),
    (Bind::Aimed, ShotMode::Aimed),
];

impl Menu {
    pub(in crate::battle_view) fn cycle(
        &mut self,
        sim: &BattleSim,
        memory: &FogMemory,
        names: &crate::results::FactionNames,
        aim: &mut ShotHover,
    ) -> bool {
        let Some(b) = sim.battle() else { return false };
        let current = match &self.screen {
            Screen::Tile(c) => Some(c.at),
            _ => None,
        };
        let mut targets = b
            .units()
            .filter(|u| u.side() == Side::Enemy && memory.visible.contains(&u.pos()))
            .map(|u| u.pos());
        let Some(first) = targets.next() else {
            return false;
        };
        let at = if current == Some(first) || targets.any(|p| Some(p) == current) {
            targets.next().unwrap_or(first)
        } else {
            first
        };
        let Some(c) = terrain::choices(sim, memory, names, at, None, None, aim.mode) else {
            return false;
        };
        self.show(c, sim, memory, names, aim);
        true
    }

    pub(in crate::battle_view) fn focus(&self) -> Option<GridPos> {
        match &self.screen {
            Screen::Cursor(c) => Some(c.at),
            Screen::Tile(c) if c.cursor.is_none() || c.has_shots() => Some(c.at),
            _ => None,
        }
    }

    pub(in crate::battle_view::hud) fn inspecting(&self) -> bool {
        matches!(self.screen, Screen::Cursor(_) | Screen::Tile(_))
    }

    pub(super) fn begin(&mut self, sim: &BattleSim) {
        if let Some(actor) = squad_active(sim).and_then(|id| sim.battle()?.unit(id)) {
            self.screen = Screen::Cursor(Cursor {
                at: actor.pos(),
                previous: actor.pos(),
                revision: (sim.generation(), sim.version()),
            });
        }
    }
}

impl Cursor {
    pub(super) fn valid(&self, sim: &BattleSim) -> bool {
        self.revision == (sim.generation(), sim.version())
    }

    pub(super) fn step(
        &mut self,
        sim: &BattleSim,
        rig: &CameraRig,
        pressed: impl Fn(Bind) -> bool,
    ) {
        use Bind::*;
        let (w, h, d) = sim.state().grid().dims();
        let mut at = self.at;
        if pressed(Up) || pressed(UpAlt) {
            at.z = at.z.saturating_add(1).min(d.saturating_sub(1));
        } else if pressed(Down) || pressed(DownAlt) {
            at.z = at.z.saturating_sub(1);
        } else {
            // Snap to a pair of orthogonal grid axes. Diagonal camera angles
            // must still let the cursor reach both colours of the checkerboard.
            let (x, y) = rig.screen_forward();
            let (dx, dy) = if x.abs() + 0.001 >= y.abs() {
                (x.signum() as i16, 0)
            } else {
                (0, y.signum() as i16)
            };
            let (dx, dy) = if pressed(NorthAlt) {
                (dx, dy)
            } else if pressed(SouthAlt) {
                (-dx, -dy)
            } else if pressed(EastAlt) {
                (-dy, dx)
            } else if pressed(WestAlt) {
                (dy, -dx)
            } else {
                return;
            };
            at.x = at.x.saturating_add_signed(dx).min(w.saturating_sub(1));
            at.y = at.y.saturating_add_signed(dy).min(h.saturating_sub(1));
        }
        if at != self.at {
            self.previous = self.at;
            self.at = at;
        }
    }

    pub(super) fn inspect(
        &self,
        sim: &BattleSim,
        memory: &FogMemory,
        names: &crate::results::FactionNames,
        aim: &mut ShotHover,
        bindings: &Bindings,
        inspect: bool,
    ) -> Option<terrain::Choices> {
        let from = sim.battle()?.unit(squad_active(sim)?)?.pos();
        let g = sim.state().grid();
        let at = self.at;
        aim.landing = Some(at);
        aim.revision = Some(self.revision);
        let near = from.z == at.z && from.x.abs_diff(at.x) <= 1 && from.y.abs_diff(at.y) <= 1;
        let rail = if g.get(at).is_none() && near {
            g.rail_to(from, at).map(|to| (from, to))
        } else if memory.visible.contains(&self.previous) && g.rail_hp(self.previous, at) > 0 {
            Some((self.previous, at))
        } else {
            None
        };
        let choices = terrain::choices(
            sim,
            memory,
            names,
            rail.map_or(at, |r| r.0),
            None,
            rail,
            aim.mode,
        );
        let name = choices.as_ref().map_or_else(
            || {
                if memory.knows(at) {
                    "No actions here"
                } else {
                    "Outside view"
                }
            },
            |c| c.heading.as_str(),
        );
        let arrows = [Bind::WestAlt, Bind::NorthAlt, Bind::SouthAlt, Bind::EastAlt]
            .map(|b| bindings.label(b))
            .join(" ");
        if memory.knows(at) {
            targeting::WalkCache::default().preview(aim, sim, memory, at, inspect);
        }
        if !inspect && rail.is_none() {
            use crate::battle_view::inspection;
            inspection::fixture(g, memory, at, aim);
            inspection::describe(sim, memory, names, at, aim);
        }
        let extra = aim
            .text
            .take()
            .map_or_else(String::new, |s| format!("\n{s}"));
        aim.text = Some(format!(
            "{}   ·   {}, {}   ·   {name}\n{arrows}  Move cursor    Enter  Actions    Esc  Back{extra}",
            super::super::floor_label(sim.location(), Some(at.z)),
            at.x,
            at.y
        ));
        choices
    }
}

/// Select with arrows or a mode shortcut. Only Enter or a deliberate click
/// on the selected option commits a target. Hover alone never changes it.
pub(super) fn choose(
    c: &mut terrain::Choices,
    pressed: impl Fn(Bind) -> bool,
    click: Option<Pick>,
) -> bool {
    let n = c.items.len();
    if n == 0 {
        return false;
    }
    if let Some(Pick::Order(i)) = click
        && i < n
    {
        // A preselected default is only a suggestion. Even if this mode
        // carried over from another target, its first click selects it.
        let confirm = !c.has_shots() || (c.chosen && c.selected == i);
        c.chosen = true;
        c.selected = i;
        return confirm;
    }
    if let Some((_, mode)) = MODES.iter().find(|(key, _)| pressed(*key))
        && let Some(i) = c.items.iter().position(|item| item.mode() == Some(*mode))
    {
        c.selected = i;
        c.chosen = true;
    } else if pressed(Bind::WestAlt) || pressed(Bind::NorthAlt) {
        c.chosen = true;
        c.selected = (c.selected + n - 1) % n;
    } else if pressed(Bind::EastAlt) || pressed(Bind::SouthAlt) {
        c.chosen = true;
        c.selected = (c.selected + 1) % n;
    }
    click == Some(Pick::Confirm)
}
