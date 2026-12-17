//! Reads the hardware and Windows itself. One failed reading never hides the
//! others.

mod display;
mod firmware;
mod machine;
mod storage;

use viro_core::report::{Probe, Report};

use crate::facts::started;

pub fn report() -> Report {
    let firmware = firmware::tables();
    Report {
        windows: machine::windows(started().windows),
        board: firmware.as_deref().map_or_else(
            || Probe::Unknown("The firmware does not describe it".into()),
            |tables| Probe::Known(firmware::board(tables)),
        ),
        processor: machine::processor().into(),
        graphics: display::graphics().into(),
        displays: display::displays().into(),
        memory: machine::memory(firmware.as_deref().unwrap_or_default()).into(),
        drives: storage::drives().into(),
        network: machine::network().into(),
        power: machine::power().into(),
        security: machine::security(),
    }
}
