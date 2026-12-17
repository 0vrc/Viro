use viro_core::error::Result;
use viro_core::report::{Drive, DriveKind};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    BusTypeNvme, CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, OPEN_EXISTING, STORAGE_BUS_TYPE,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_PROPERTY_ID,
    STORAGE_PROPERTY_QUERY, StorageDeviceProperty, StorageDeviceSeekPenaltyProperty,
};
use windows::core::{HSTRING, Owned};

use crate::Context;

/// Drives inside the PC. Network and removable drives are left out.
pub fn drives() -> Result<Vec<Drive>> {
    const FIXED: u32 = 3;
    let system = std::env::var("SystemDrive").unwrap_or_default();
    // SAFETY: takes no input.
    let present = unsafe { GetLogicalDrives() };
    ('A'..='Z')
        .enumerate()
        .filter(|(index, _)| present & (1 << index) != 0)
        .map(|(_, letter)| letter)
        // SAFETY: Windows only reads the path, which outlives the call.
        .filter(|letter| unsafe { GetDriveTypeW(&root(*letter)) } == FIXED)
        .map(|letter| drive(letter, system.starts_with(letter)))
        .collect()
}

fn root(letter: char) -> HSTRING {
    HSTRING::from(format!(r"{letter}:\"))
}

fn drive(letter: char, system: bool) -> Result<Drive> {
    let (mut bytes, mut free_bytes) = (0, 0);
    // SAFETY: the path and both outputs outlive the call.
    unsafe { GetDiskFreeSpaceExW(&root(letter), None, Some(&mut bytes), Some(&mut free_bytes)) }
        .context("read the free space")?;
    let (model, kind) = hardware(letter).unwrap_or((None, DriveKind::Unknown));
    Ok(Drive {
        letter,
        model,
        kind,
        system,
        bytes,
        free_bytes,
    })
}

/// `None` when the drive does not answer, as with some virtual disks.
fn hardware(letter: char) -> Option<(Option<String>, DriveKind)> {
    let path = HSTRING::from(format!(r"\\.\{letter}:"));
    // SAFETY: no access rights are asked for, which is enough for questions about
    // the device, and the handle is closed when this function ends.
    let volume = unsafe {
        Owned::new(
            CreateFileW(
                &path,
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
            .ok()?,
        )
    };
    let (model, bus) = describe(&query(*volume, StorageDeviceProperty)?)?;
    let kind = if bus == BusTypeNvme {
        DriveKind::Nvme
    } else {
        // Two sizes, then one byte: whether the drive must move a head first.
        match query(*volume, StorageDeviceSeekPenaltyProperty)
            .as_deref()
            .and_then(|answer| answer.get(8))
        {
            Some(0) => DriveKind::Ssd,
            Some(_) => DriveKind::HardDisk,
            None => DriveKind::Unknown,
        }
    };
    Some((model, kind))
}

fn query(volume: HANDLE, property: STORAGE_PROPERTY_ID) -> Option<Vec<u8>> {
    let question = STORAGE_PROPERTY_QUERY {
        PropertyId: property,
        QueryType: PropertyStandardQuery,
        ..Default::default()
    };
    let mut answer = vec![0; 1024];
    let mut written = 0;
    // SAFETY: both buffers have the sizes that are passed with them.
    unsafe {
        DeviceIoControl(
            volume,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some((&raw const question).cast()),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some(answer.as_mut_ptr().cast()),
            answer.len() as u32,
            Some(&mut written),
            None,
        )
    }
    .ok()?;
    answer.truncate(written as usize);
    Some(answer)
}

/// The model and the connection, from places fixed by STORAGE_DEVICE_DESCRIPTOR.
fn describe(answer: &[u8]) -> Option<(Option<String>, STORAGE_BUS_TYPE)> {
    const PRODUCT_OFFSET: usize = 16;
    const BUS: usize = 28;
    let number = |at: usize| {
        let bytes: [u8; 4] = answer.get(at..at + 4)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes))
    };
    let bus = STORAGE_BUS_TYPE(number(BUS)?.cast_signed());
    let model = match number(PRODUCT_OFFSET)? as usize {
        0 => None,
        start => answer.get(start..).map(|text| {
            let end = text.iter().position(|byte| *byte == 0);
            String::from_utf8_lossy(&text[..end.unwrap_or(text.len())])
                .trim()
                .to_owned()
        }),
    };
    Some((model.filter(|model| !model.is_empty()), bus))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_is_found_through_its_offset() {
        let mut answer = vec![0; 40];
        answer[16] = 32;
        answer[28] = 17;
        answer[32..38].copy_from_slice(b"SSD 1 ");
        let (model, bus) = describe(&answer).unwrap();
        assert_eq!(model.as_deref(), Some("SSD 1"));
        assert_eq!(bus, BusTypeNvme);
        assert!(describe(&answer[..20]).is_none());
    }
}
