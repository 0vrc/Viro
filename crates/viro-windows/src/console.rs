use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};

/// `viro.exe` is a windowed program, so it has no console of its own. This lets
/// `viro.exe restore --all` print to the terminal that started it.
pub fn attach_to_parent() {
    // SAFETY: takes no pointers. Failure only means there is no parent console.
    let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}
