use common::{
    messages::harness_prelude::CartographerToAdmiralty,
    shared::{ShipId, TurnMode},
};

use crate::model::{DeadlineError, Model, validate_deadline};

/// Something the user did in the GUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Play,
    Pause,
    Step,
    SetMode(TurnMode),
    SetDeadline(u32),
    ExpireTurn(ShipId),
    Dump,
}

impl Action {
    /// Updates the local model and returns the command to send, if any.
    ///
    /// The model only records what was requested; what the Admiralty actually
    /// does is learned from the next message it sends.
    ///
    /// # Errors
    /// [`DeadlineError`] when a deadline is out of range: nothing is sent.
    pub fn apply(self, model: &mut Model) -> Result<Option<CartographerToAdmiralty>, DeadlineError> {
        Ok(match self {
            Action::Play => {
                model.set_paused(false);
                Some(CartographerToAdmiralty::Resume)
            }
            Action::Pause => {
                model.set_paused(true);
                Some(CartographerToAdmiralty::Pause)
            }
            Action::Step => {
                model.set_paused(true);
                Some(CartographerToAdmiralty::Step)
            }
            Action::SetMode(mode) => Some(CartographerToAdmiralty::SetMode { mode }),
            Action::SetDeadline(ms) => {
                let deadline_ms = validate_deadline(ms)?;
                model.set_deadline_requested(deadline_ms);
                Some(CartographerToAdmiralty::SetDeadline { deadline_ms })
            }
            Action::ExpireTurn(ship) => Some(CartographerToAdmiralty::ExpireTurn { ship }),
            Action::Dump => Some(CartographerToAdmiralty::Dump),
        })
    }
}
