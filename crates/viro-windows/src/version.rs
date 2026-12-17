use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::System::SystemInformation::OSVERSIONINFOW;

/// The true Windows build number. `GetVersionEx` can report a compatibility value.
pub fn windows_build() -> u32 {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid structure with its size field set.
    // RtlGetVersion is documented to always succeed.
    let _ = unsafe { RtlGetVersion(&mut info) };
    info.dwBuildNumber
}

#[cfg(test)]
mod tests {
    #[test]
    fn reports_a_supported_build() {
        assert!(super::windows_build() >= 17763);
    }
}
