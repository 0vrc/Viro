//! Prints what VIRO reads for every tweak on this PC. Changes nothing.

use viro_core::plan::Histories;
use viro_core::state::states;
use viro_windows::facts::{facts, started};
use viro_windows::settings::Windows;

fn main() {
    let (facts, started) = (facts(), started());
    println!("{facts:#?}\n{started:?}\n");
    for state in states(&Windows, &facts, started, Histories::default()) {
        println!("{:<36} {:?}", state.id, state.current);
        for setting in state.settings {
            println!("    {} = {}", setting.location, setting.value);
        }
    }
}
