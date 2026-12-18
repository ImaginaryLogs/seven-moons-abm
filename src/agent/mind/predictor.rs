//! What a dwarf expects to happen. The scratchpad measures surprise against it; a
//! learned model can replace it later. See docs/zettels/1j-jepa-scratchpad.md.

use crate::action::{apply, Action};
use crate::status::Status;
use crate::world::expected_decay;

pub trait Predictor {
    /// The state expected after `action` and one tick, or `None` if the action is
    /// impossible.
    fn predict(&self, status: Status, action: Action) -> Option<Status>;
}

/// The effects table and average decay, with no knowledge of relationships. So it
/// is wrong exactly when a bond changes what sharing gives.
#[derive(Debug, Clone, Copy, Default)]
pub struct RulebookPredictor;

impl Predictor for RulebookPredictor {
    fn predict(&self, status: Status, action: Action) -> Option<Status> {
        apply(status, action).ok().map(expected_decay)
    }
}
