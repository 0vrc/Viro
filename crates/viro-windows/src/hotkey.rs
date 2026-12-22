//! Keys that work while another program is in front.

use viro_core::error::{Result, ViroError};
use viro_core::memory::Shortcut;

/// The keys belong to VIRO for as long as this lives.
pub struct Hotkey;

impl Hotkey {
    /// Calls `pressed` on a thread of its own, once for each press. Fails when
    /// another program has registered the same keys.
    pub fn register(_shortcut: &Shortcut, _pressed: impl Fn() + Send + 'static) -> Result<Self> {
        Err(ViroError::Unsupported {
            reason: "VIRO has no shortcuts yet".into(),
        })
    }
}
