//! Windows ships a definition of every policy it reads. A tweak that writes a
//! policy Windows does not define would do nothing, so this compares the two.

use std::fs;
use std::path::PathBuf;

use viro_core::catalog;
use viro_core::resource::{Resource, Scope};
use viro_core::tweak::{Tab, Tweak};

/// Browsers and Visual Studio read these themselves, and their makers publish
/// the definitions.
const BROWSERS: [&str; 4] = [
    r"software\policies\microsoft\edge",
    r"software\policies\google\chrome",
    r"software\policies\mozilla\firefox",
    r"software\policies\microsoft\visualstudio\sqm",
];

/// Windows versions older than the ones VIRO supports.
const RETIRED: [&str; 6] = [
    "winblueonly",
    "redistonly",
    "windowsvistato7",
    "windows7toxp",
    "up_to_rs2",
    "windows8_or_windows_6_3_only",
];

fn definitions() -> Vec<String> {
    let windows = std::env::var_os("SystemRoot").unwrap();
    let folder = PathBuf::from(windows).join("PolicyDefinitions");
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "admx"))
        .flat_map(|path| {
            let text = text(&fs::read(path).unwrap()).to_lowercase();
            text.split("<policy")
                .skip(1)
                .filter(|policy| policy.starts_with(char::is_whitespace))
                .map(|policy| policy.split("</policy>").next().unwrap().to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Most of the files are UTF-8, and a few are UTF-16.
fn text(bytes: &[u8]) -> String {
    match bytes {
        [0xff, 0xfe, rest @ ..] => {
            let units: Vec<u16> = rest
                .as_chunks()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn policies() -> impl Iterator<Item = (&'static Tweak, String, String)> {
    catalog::tweaks()
        .filter(|tweak| tweak.tab() == Tab::Policy)
        .flat_map(|tweak| {
            tweak.choices[0]
                .targets
                .iter()
                .map(move |target| match &target.resource {
                    Resource::Registry { key, name, .. } => {
                        (tweak, key.to_lowercase(), name.to_lowercase())
                    }
                    other => panic!("{} mixes a policy with {other}", tweak.id),
                })
        })
}

#[test]
fn windows_defines_every_policy_viro_writes() {
    let definitions = definitions();
    let mut missing = Vec::new();
    for (tweak, key, name) in policies() {
        if BROWSERS.contains(&key.as_str()) {
            continue;
        }
        let found = definitions.iter().any(|policy| {
            policy.contains(&format!("key=\"{key}\""))
                && policy.contains(&format!("valuename=\"{name}\""))
                && !RETIRED.iter().any(|retired| policy.contains(retired))
        });
        if !found {
            missing.push(format!("{}: {key}\\{name}", tweak.id));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// Windows lets only administrators write the policies of an account, so these
/// would always fail from the interface process.
#[test]
fn policies_belong_to_the_whole_pc() {
    for (tweak, ..) in policies() {
        assert_eq!(tweak.scope(), Scope::Machine, "{}", tweak.id);
    }
}
