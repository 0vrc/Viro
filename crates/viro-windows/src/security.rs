use viro_core::error::Result;
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::core::PCWSTR;

use crate::Context;

/// A security descriptor that Windows allocated.
pub(crate) struct Descriptor(pub PSECURITY_DESCRIPTOR);

impl Descriptor {
    pub const fn empty() -> Self {
        Self(PSECURITY_DESCRIPTOR(std::ptr::null_mut()))
    }

    /// # Safety
    /// `rules` must point to a null-terminated string.
    pub unsafe fn parse(rules: PCWSTR, action: &str) -> Result<Self> {
        let mut descriptor = Self::empty();
        // SAFETY: the caller guarantees the string, and Drop frees the result.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                rules,
                SDDL_REVISION_1,
                &mut descriptor.0,
                None,
            )
        }
        .context(action)?;
        Ok(descriptor)
    }

    /// Valid for as long as `self` is.
    pub fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0.0,
            bInheritHandle: false.into(),
        }
    }
}

impl Drop for Descriptor {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            // SAFETY: Windows allocated this with LocalAlloc, and it is freed once.
            unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
        }
    }
}
