use windows::Win32::System::Com::{
    COINIT, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED, CoInitializeEx,
    CoUninitialize,
};

/// Keeps COM ready on this thread. A thread that already uses COM differently
/// keeps its own mode, which works for everything VIRO calls.
pub(crate) struct Apartment(bool);

impl Apartment {
    /// The shell needs this kind.
    pub fn single() -> Self {
        Self::enter(COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
    }

    pub fn multi() -> Self {
        Self::enter(COINIT_MULTITHREADED)
    }

    fn enter(mode: COINIT) -> Self {
        // SAFETY: balanced by CoUninitialize on drop, only when this succeeded.
        Self(unsafe { CoInitializeEx(None, mode) }.is_ok())
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: matches the successful CoInitializeEx on this same thread.
            unsafe { CoUninitialize() };
        }
    }
}
