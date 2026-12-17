//! The tables that the PC's firmware fills in, in the SMBIOS format.

use viro_core::report::{Board, Module};
use windows::Win32::System::SystemInformation::{GetSystemFirmwareTable, RSMB};

pub fn tables() -> Option<Vec<u8>> {
    // SAFETY: the first call only asks for the size, and the second receives a
    // buffer of that size.
    let buffer = unsafe {
        let size = GetSystemFirmwareTable(RSMB, 0, None);
        let mut buffer = vec![0; size as usize];
        let written = GetSystemFirmwareTable(RSMB, 0, Some(&mut buffer));
        buffer.truncate(written as usize);
        buffer
    };
    // Windows puts an eight-byte header before the tables.
    buffer.get(8..).map(<[u8]>::to_vec)
}

/// One entry: its fields, and the texts they point into by number.
struct Entry<'a> {
    kind: u8,
    fields: &'a [u8],
    texts: Vec<&'a [u8]>,
}

impl Entry<'_> {
    fn byte(&self, at: usize) -> u8 {
        self.fields.get(at).copied().unwrap_or(0)
    }

    fn word(&self, at: usize) -> u16 {
        u16::from_le_bytes([self.byte(at), self.byte(at + 1)])
    }

    fn double(&self, at: usize) -> u32 {
        u32::from(self.word(at)) | u32::from(self.word(at + 2)) << 16
    }

    /// Makers leave filler such as "Default string" when they set nothing.
    fn text(&self, at: usize) -> String {
        const FILLER: [&str; 5] = [
            "default string",
            "to be filled by o.e.m.",
            "system manufacturer",
            "system product name",
            "not applicable",
        ];
        let text = usize::from(self.byte(at))
            .checked_sub(1)
            .and_then(|index| self.texts.get(index))
            .map(|text| String::from_utf8_lossy(text).trim().to_owned())
            .unwrap_or_default();
        if FILLER.contains(&text.to_lowercase().as_str()) {
            String::new()
        } else {
            text
        }
    }
}

fn entries(mut tables: &[u8]) -> Vec<Entry<'_>> {
    let mut entries = Vec::new();
    while let [kind, length, ..] = *tables {
        let length = usize::from(length);
        if length < 4 || tables.len() < length {
            break;
        }
        let (fields, rest) = tables.split_at(length);
        let Some(end) = rest.windows(2).position(|pair| pair == [0, 0]) else {
            break;
        };
        let texts = rest[..end]
            .split(|byte| *byte == 0)
            .filter(|text| !text.is_empty())
            .collect();
        entries.push(Entry {
            kind,
            fields,
            texts,
        });
        tables = &rest[end + 2..];
    }
    entries
}

pub fn board(tables: &[u8]) -> Board {
    let mut board = Board::default();
    for entry in entries(tables) {
        match entry.kind {
            0 => board.firmware = join(&[entry.text(0x05), entry.text(0x08)]),
            1 => {
                // Lenovo puts an order code where others put the name.
                let maker = entry.text(0x04);
                let (product, version) = (entry.text(0x05), entry.text(0x06));
                let is_lenovo = maker.eq_ignore_ascii_case("lenovo");
                let name = if is_lenovo && !version.is_empty() {
                    version
                } else {
                    product
                };
                board.computer = join(&[maker, name]);
            }
            // A PC can list several boards. The first is the main one.
            2 if board.board.is_empty() => {
                board.board = join(&[entry.text(0x04), entry.text(0x05)]);
            }
            _ => {}
        }
    }
    board
}

fn join(parts: &[String]) -> String {
    let parts: Vec<&str> = parts
        .iter()
        .map(String::as_str)
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(" ")
}

/// The installed modules and the number of slots.
pub fn modules(tables: &[u8]) -> (Vec<Module>, u32) {
    const MEMORY_DEVICE: u8 = 17;
    let devices: Vec<Entry> = entries(tables)
        .into_iter()
        .filter(|entry| entry.kind == MEMORY_DEVICE)
        .collect();
    let modules = devices.iter().filter_map(module).collect();
    (modules, devices.len() as u32)
}

fn module(entry: &Entry) -> Option<Module> {
    const LARGE: u16 = 0x7FFF;
    const UNKNOWN: u16 = 0xFFFF;
    const IN_KILOBYTES: u16 = 0x8000;
    let bytes = match entry.word(0x0C) {
        0 | UNKNOWN => return None,
        LARGE => u64::from(entry.double(0x1C) & 0x7FFF_FFFF) << 20,
        size if size & IN_KILOBYTES != 0 => u64::from(size & 0x7FFF) << 10,
        size => u64::from(size) << 20,
    };
    Some(Module {
        bytes,
        kind: match entry.byte(0x12) {
            0x18 => "DDR3",
            0x1A => "DDR4",
            0x1D => "LPDDR3",
            0x1E => "LPDDR4",
            0x22 => "DDR5",
            0x23 => "LPDDR5",
            _ => "",
        }
        .to_owned(),
        // DIMM and SODIMM. Soldered memory uses other numbers.
        removable: matches!(entry.byte(0x0E), 0x09 | 0x0D),
        rated_speed: speed(entry.word(0x15)),
        speed: speed(entry.word(0x20)),
    })
}

fn speed(value: u16) -> u32 {
    if value == u16::MAX {
        0
    } else {
        u32::from(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_device(size: u16, large: u32, form: u8) -> Vec<u8> {
        let mut entry = vec![0; 0x22];
        entry[0] = 17;
        entry[1] = 0x22;
        entry[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
        entry[0x0E] = form;
        entry[0x12] = 0x22;
        entry[0x15..0x17].copy_from_slice(&5600u16.to_le_bytes());
        entry[0x1C..0x20].copy_from_slice(&large.to_le_bytes());
        entry[0x20..0x22].copy_from_slice(&4800u16.to_le_bytes());
        entry.extend([0, 0]);
        entry
    }

    fn ddr5(bytes: u64, removable: bool) -> Module {
        Module {
            bytes,
            kind: "DDR5".into(),
            removable,
            rated_speed: 5600,
            speed: 4800,
        }
    }

    #[test]
    fn modules_are_read_and_empty_slots_are_counted() {
        let mut tables = memory_device(8192, 0, 0x0D);
        tables.extend(memory_device(0x7FFF, 65536, 0x0B));
        tables.extend(memory_device(0, 0, 0x0D));
        let (modules, slots) = modules(&tables);
        assert_eq!(slots, 3);
        assert_eq!(modules, [ddr5(8 << 30, true), ddr5(64 << 30, false)]);
    }

    #[test]
    fn filler_text_is_dropped() {
        let mut tables = vec![1, 6, 0, 0, 1, 2];
        tables.extend(b"Lenovo\0LOQ\0\0");
        tables.extend([2, 6, 0, 0, 1, 2]);
        tables.extend(b"Default string\0B650\0\0");
        let board = board(&tables);
        assert_eq!(board.computer, "Lenovo LOQ");
        assert_eq!(board.board, "B650");
    }

    #[test]
    fn lenovo_computers_get_their_shop_name() {
        let mut tables = vec![1, 7, 0, 0, 1, 2, 3];
        tables.extend(b"LENOVO\083DV\0LOQ 15IRX9\0\0");
        assert_eq!(board(&tables).computer, "LENOVO LOQ 15IRX9");
    }

    #[test]
    fn damaged_tables_end_the_list() {
        assert!(entries(&[17, 2, 0, 0]).is_empty());
        assert!(entries(&[17, 200, 0, 0, 1]).is_empty());
        assert!(entries(&[1, 4, 0, 0, b'a']).is_empty());
    }
}
