//! The one item a patrol brings from its employer, on top of its kit (ADR 0022). A gun goes to
//! the gunman when the patrol is armed (`patrol`). Anything else goes to somebody without one.
use super::*;
use crate::crews::Crew;
use crate::equipment::Belt;
use crate::issue::Signature;

impl Unit {
    /// Somebody on a patrol with their employer's item.
    pub fn with_signature(mut self, item: Signature) -> Self {
        if let Some(gun) = item.gun() {
            return self.with_weapon(gun);
        }
        match item {
            Signature::Shotgun => {}
            Signature::Hammer => self.hammer = true,
            Signature::Tonic => self.belt = [Belt::Tonic, Belt::None],
        }
        self
    }
}

impl Battle {
    /// Hand out the patrol's item. Call it once everyone is in place and armed. The gang's own
    /// job comes first, so a small patrol can end up without it.
    pub(crate) fn issue_signature(&mut self) {
        let Some(item) = self
            .issue
            .and_then(|i| i.signature)
            .filter(|s| s.gun().is_none())
        else {
            return;
        };
        let busy = self
            .errand_runner()
            .filter(|_| self.crew.is_some_and(Crew::runs_errands));
        let carrier = self
            .units
            .iter_mut()
            .map(|(u, _)| u)
            .filter(|u| {
                u.side == Side::Enemy
                    && u.kind == UnitKind::Standard
                    && u.weapon.is_none()
                    && Some(u.id) != busy
            })
            .min_by_key(|u| u.id);
        if let Some(carrier) = carrier {
            *carrier = carrier.clone().with_signature(item);
        }
    }

    /// Whether this one still has a tonic to drink. A turned one has forgotten what it is for.
    pub fn has_dose(&self, id: UnitId) -> bool {
        self.unit(id).is_some_and(|u| {
            u.side == Side::Enemy
                && u.kind == UnitKind::Standard
                && u.down.is_none()
                && u.holds(Belt::Tonic)
        })
    }
}
