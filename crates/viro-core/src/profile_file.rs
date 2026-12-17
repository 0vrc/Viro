//! A profile saved as a file, to keep or to share. It names tweaks and choices
//! only, so a file from a stranger can do no more than the Tweaks page can.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::error::{Result, ViroError};

const FORMAT: u32 = 1;
const MAX_NAME: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    viro_profile: u32,
    name: String,
    choices: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Imported {
    pub name: String,
    pub choices: Vec<(String, String)>,
    /// Entries this version of VIRO does not know. They are left out.
    pub unknown: Vec<String>,
}

pub fn write(name: &str, choices: Vec<(String, String)>) -> Result<String> {
    let (known, _) = split(choices);
    serde_json::to_string_pretty(&File {
        viro_profile: FORMAT,
        name: short(name),
        choices: known.into_iter().collect(),
    })
    .map_err(|error| unreadable(&error.to_string()))
}

pub fn read(text: &str) -> Result<Imported> {
    let file: File = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|_| unreadable("it is not a VIRO profile"))?;
    if file.viro_profile != FORMAT {
        return Err(unreadable("a newer version of VIRO made it"));
    }
    let (choices, unknown) = split(file.choices);
    Ok(Imported {
        name: short(&file.name),
        choices,
        unknown,
    })
}

fn split(
    choices: impl IntoIterator<Item = (String, String)>,
) -> (Vec<(String, String)>, Vec<String>) {
    let (known, unknown): (Vec<_>, Vec<_>) = choices.into_iter().partition(|(tweak, choice)| {
        catalog::find(tweak).is_some_and(|tweak| tweak.choice(choice).is_some())
    });
    (known, unknown.into_iter().map(|(tweak, _)| tweak).collect())
}

fn short(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|letter| !letter.is_control())
        .take(MAX_NAME)
        .collect();
    match name.trim() {
        "" => "Unnamed profile".into(),
        name => name.into(),
    }
}

fn unreadable(reason: &str) -> ViroError {
    ViroError::Unsupported {
        reason: format!("The profile could not be used: {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_survives_the_trip_through_a_file() {
        let choices = vec![("gaming.game-mode".to_owned(), "on".to_owned())];
        let text = write("My PC", choices.clone()).unwrap();
        let read = read(&text).unwrap();
        assert_eq!((read.name.as_str(), &read.choices), ("My PC", &choices));
        assert!(read.unknown.is_empty());
    }

    #[test]
    fn unknown_entries_are_reported_and_left_out() {
        let read = read(
            r#"{"viroProfile":1,"name":" ","choices":{"gaming.game-mode":"sideways","no.such":"on"}}"#,
        )
        .unwrap();
        assert_eq!(read.name, "Unnamed profile");
        assert!(read.choices.is_empty());
        assert_eq!(read.unknown, ["gaming.game-mode", "no.such"]);
    }

    #[test]
    fn other_files_are_refused() {
        assert!(read("not json").is_err());
        assert!(read(r#"{"viroProfile":9,"name":"a","choices":{}}"#).is_err());
    }
}
