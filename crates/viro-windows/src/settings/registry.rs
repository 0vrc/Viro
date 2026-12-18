use viro_core::error::{Result, ViroError};
use viro_core::resource::{Hive, Reading, Value};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};
use windows::Win32::System::Registry::{HKEY, KEY_WOW64_64KEY, RegDeleteKeyExW};
use windows::core::HSTRING;
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE, Type};

use crate::{Context, check};

const READ: &str = "read the registry";
const WRITE: &str = "write to the registry";

pub fn root(hive: Hive) -> &'static Key {
    match hive {
        Hive::CurrentUser => CURRENT_USER,
        Hive::LocalMachine => LOCAL_MACHINE,
    }
}

pub fn is_missing(error: &windows::core::Error) -> bool {
    [ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND]
        .iter()
        .any(|missing| error.code() == missing.to_hresult())
}

pub fn open(hive: Hive, path: &str) -> Result<Option<Key>> {
    match root(hive).open(path) {
        Ok(key) => Ok(Some(key)),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error).context(READ),
    }
}

/// A string value, or `None` when it or its key is missing.
pub fn text(hive: Hive, path: &str, name: &str) -> Result<Option<String>> {
    match read(hive, path, name)? {
        Reading::Value(Value::Text(text)) => Ok(Some(text.into_owned())),
        _ => Ok(None),
    }
}

pub fn read(hive: Hive, path: &str, name: &str) -> Result<Reading> {
    let Some(key) = open(hive, path)? else {
        return Ok(Reading::Value(Value::KeyMissing(
            deepest(hive, path)?.into(),
        )));
    };
    let value = match key.get_value(name) {
        Ok(value) => value,
        Err(error) if is_missing(&error) => return Ok(Reading::Value(Value::Absent)),
        Err(error) => return Err(error).context(READ),
    };
    // VIRO must be able to put back exactly what it found, so a kind of value it
    // cannot store is refused instead of converted.
    let unexpected = || Reading::Unavailable("It holds an unexpected kind of value".into());
    Ok(match value.ty() {
        Type::U32 => value.as_ref().try_into().map_or_else(
            |_| unexpected(),
            |bytes| Reading::Value(Value::Number(u32::from_le_bytes(bytes))),
        ),
        Type::String => String::try_from(value).map_or_else(
            |_| unexpected(),
            |text| Reading::Value(Value::Text(text.into())),
        ),
        Type::Bytes => Reading::Value(Value::Binary(value.as_ref().to_vec().into())),
        _ => unexpected(),
    })
}

/// The longest part of the path that exists.
fn deepest(hive: Hive, path: &str) -> Result<String> {
    let mut path = path;
    while let Some((parent, _)) = path.rsplit_once('\\') {
        if open(hive, parent)?.is_some() {
            return Ok(parent.to_owned());
        }
        path = parent;
    }
    Ok(String::new())
}

pub fn write(hive: Hive, path: &str, name: &str, value: &Value) -> Result<()> {
    match value {
        Value::Absent => remove(hive, path, name),
        Value::KeyMissing(kept) => {
            remove(hive, path, name)?;
            prune(hive, path, kept)
        }
        Value::Number(_) | Value::Text(_) | Value::Binary(_) => {
            let key = root(hive)
                .options()
                .read()
                .write()
                .create()
                .open(path)
                .context(WRITE)?;
            match value {
                Value::Number(number) => key.set_u32(name, *number),
                Value::Text(text) => key.set_string(name, text),
                Value::Binary(bytes) => key.set_bytes(name, Type::Bytes, bytes),
                _ => unreachable!("matched above"),
            }
            .context(WRITE)
        }
        Value::Flag(_) | Value::Start(_) | Value::Plan(_) | Value::SystemDefault => {
            Err(ViroError::Unsupported {
                reason: format!("The registry cannot hold \"{value}\""),
            })
        }
    }
}

fn remove(hive: Hive, path: &str, name: &str) -> Result<()> {
    let key = match root(hive).options().read().write().open(path) {
        Ok(key) => key,
        Err(error) if is_missing(&error) => return Ok(()),
        Err(error) => return Err(error).context(WRITE),
    };
    match key.remove_value(name) {
        Err(error) if !is_missing(&error) => Err(error).context(WRITE),
        _ => Ok(()),
    }
}

/// Removes the keys VIRO had to create, from the deepest up, and stops at the
/// first one that holds anything else.
fn prune(hive: Hive, path: &str, kept: &str) -> Result<()> {
    let mut path = path;
    while path.len() > kept.len() {
        if let Some(key) = open(hive, path)? {
            let holds_keys = key.keys().context(READ)?.next().is_some();
            let holds_values = key.values().context(READ)?.next().is_some();
            if holds_keys || holds_values {
                return Ok(());
            }
            drop(key);
            let root = HKEY(root(hive).as_raw());
            // SAFETY: the root key is always open and the path outlives the call.
            let removed =
                unsafe { RegDeleteKeyExW(root, &HSTRING::from(path), KEY_WOW64_64KEY.0, None) };
            check(removed, &format!("remove the empty key {hive}\\{path}"))?;
        }
        path = path.rsplit_once('\\').map_or("", |(parent, _)| parent);
    }
    Ok(())
}

/// Reads one `name=value;` entry of a string.
pub fn read_field(hive: Hive, path: &str, name: &str, field: &str) -> Result<Reading> {
    Ok(match read(hive, path, name)? {
        Reading::Value(Value::Text(text)) => Reading::Value(
            find_field(&text, field)
                .map_or(Value::Absent, |value| Value::Text(value.to_owned().into())),
        ),
        Reading::Value(value) if !value.is_absent() => {
            Reading::Unavailable("It holds an unexpected kind of value".into())
        }
        reading => reading,
    })
}

pub fn write_field(hive: Hive, path: &str, name: &str, field: &str, value: &Value) -> Result<()> {
    let text = text(hive, path, name)?.unwrap_or_default();
    let new = match value {
        Value::Text(value) => with_field(&text, field, Some(value)),
        value if value.is_absent() => with_field(&text, field, None),
        _ => {
            return Err(ViroError::Unsupported {
                reason: format!("This setting cannot hold \"{value}\""),
            });
        }
    };
    if !new.is_empty() {
        write(hive, path, name, &Value::Text(new.into()))
    } else if let Value::KeyMissing(_) = value {
        write(hive, path, name, value)
    } else {
        write(hive, path, name, &Value::Absent)
    }
}

fn find_field<'a>(text: &'a str, field: &str) -> Option<&'a str> {
    text.split(';')
        .filter_map(|entry| entry.split_once('='))
        .find(|(name, _)| *name == field)
        .map(|(_, value)| value)
}

/// Changes one entry and leaves the others exactly as they were.
fn with_field(text: &str, field: &str, value: Option<&str>) -> String {
    let mut found = false;
    let mut entries: Vec<String> = Vec::new();
    for entry in text.split(';').filter(|entry| !entry.is_empty()) {
        if entry.split_once('=').is_some_and(|(name, _)| name == field) {
            if let (Some(value), false) = (value, found) {
                entries.push(format!("{field}={value}"));
            }
            found = true;
        } else {
            entries.push(entry.to_owned());
        }
    }
    if let (Some(value), false) = (value, found) {
        entries.push(format!("{field}={value}"));
    }
    entries
        .into_iter()
        .map(|entry| entry + ";")
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIVE: Hive = Hive::CurrentUser;

    /// A key of its own under HKCU\Software, removed when the test ends.
    struct Scratch(String);

    impl Scratch {
        fn new(name: &str) -> Self {
            let path = format!(r"Software\VIRO test {} {name}", std::process::id());
            CURRENT_USER.create(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = CURRENT_USER.remove_tree(&self.0);
        }
    }

    fn value(path: &str, name: &str) -> Value {
        match read(HIVE, path, name).unwrap() {
            Reading::Value(value) => value,
            Reading::Unavailable(reason) => panic!("{reason}"),
        }
    }

    #[test]
    fn each_kind_of_value_survives_a_round_trip() {
        let scratch = Scratch::new("kinds");
        for expected in [
            Value::Number(u32::MAX),
            Value::Text("".into()),
            Value::Text("a b".into()),
            Value::Binary(vec![1, 0, 255].into()),
            Value::Absent,
        ] {
            write(HIVE, &scratch.0, "name", &expected).unwrap();
            assert_eq!(value(&scratch.0, "name"), expected);
        }
    }

    #[test]
    fn the_default_value_of_a_key_can_be_used() {
        let scratch = Scratch::new("default");
        assert_eq!(value(&scratch.0, ""), Value::Absent);
        write(HIVE, &scratch.0, "", &Value::Text("".into())).unwrap();
        assert_eq!(value(&scratch.0, ""), Value::Text("".into()));
    }

    #[test]
    fn undo_removes_only_the_keys_that_were_created() {
        let scratch = Scratch::new("created");
        let deep = format!(r"{}\one\two", scratch.0);
        let before = value(&deep, "name");
        assert_eq!(before, Value::KeyMissing(scratch.0.clone().into()));

        write(HIVE, &deep, "name", &Value::Number(1)).unwrap();
        write(HIVE, &deep, "name", &before).unwrap();
        assert_eq!(value(&deep, "name"), before);
        assert!(open(HIVE, &scratch.0).unwrap().is_some());
    }

    #[test]
    fn undo_keeps_a_created_key_that_now_holds_something_else() {
        let scratch = Scratch::new("shared");
        let deep = format!(r"{}\one\two", scratch.0);
        let before = value(&deep, "name");
        write(HIVE, &deep, "name", &Value::Number(1)).unwrap();
        write(HIVE, &deep, "other", &Value::Number(2)).unwrap();
        write(HIVE, &deep, "name", &before).unwrap();
        assert_eq!(value(&deep, "other"), Value::Number(2));
        assert_eq!(value(&deep, "name"), Value::Absent);
    }

    #[test]
    fn a_kind_that_cannot_be_restored_is_refused() {
        let scratch = Scratch::new("unknown");
        let key = CURRENT_USER.create(&scratch.0).unwrap();
        key.set_u64("name", 1).unwrap();
        assert!(matches!(
            read(HIVE, &scratch.0, "name").unwrap(),
            Reading::Unavailable(_)
        ));
    }

    #[test]
    fn a_field_changes_without_touching_its_neighbours() {
        let text = "VRROptimizeEnable=0;SwapEffectUpgradeEnable=1;";
        assert_eq!(find_field(text, "SwapEffectUpgradeEnable"), Some("1"));
        assert_eq!(
            with_field(text, "VRROptimizeEnable", Some("1")),
            "VRROptimizeEnable=1;SwapEffectUpgradeEnable=1;"
        );
        assert_eq!(
            with_field(text, "AutoHDREnable", Some("1")),
            "VRROptimizeEnable=0;SwapEffectUpgradeEnable=1;AutoHDREnable=1;"
        );
        assert_eq!(
            with_field(text, "VRROptimizeEnable", None),
            "SwapEffectUpgradeEnable=1;"
        );
        assert_eq!(with_field("", "A", None), "");
    }

    #[test]
    fn undoing_a_field_leaves_no_empty_string_behind() {
        let scratch = Scratch::new("field");
        let key = format!(r"{}\new", scratch.0);
        let before = match read_field(HIVE, &key, "name", "A").unwrap() {
            Reading::Value(value) => value,
            Reading::Unavailable(reason) => panic!("{reason}"),
        };
        write_field(HIVE, &key, "name", "A", &Value::Text("1".into())).unwrap();
        assert_eq!(value(&key, "name"), Value::Text("A=1;".into()));
        write_field(HIVE, &key, "name", "A", &before).unwrap();
        assert!(open(HIVE, &key).unwrap().is_none());
    }
}
