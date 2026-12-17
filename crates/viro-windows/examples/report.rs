//! Prints what VIRO reads about this PC. Changes nothing.

fn main() {
    let report = viro_windows::probe::report();
    println!("{report:#?}");
    println!("{:#?}", viro_core::report::findings(&report));
}
