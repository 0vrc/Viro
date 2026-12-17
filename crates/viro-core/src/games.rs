//! Settings that Windows keeps for each program. Both are also in Windows, and
//! neither touches the game's own files.

use serde::{Deserialize, Serialize};

use crate::error::{Result, ViroError};
use crate::journal::Step;
use crate::resource::{Hive, Reading, Resource, System, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
#[serde(rename_all = "camelCase")]
pub enum GameSetting {
    /// Which graphics card runs the game.
    Graphics,
    FullscreenOptimizations,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct Game {
    pub program: String,
    pub name: String,
    /// The program file is still there.
    pub installed: bool,
    pub settings: Vec<GameState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct GameState {
    pub setting: GameSetting,
    pub subject: String,
    /// `None` when it holds a value VIRO does not offer.
    pub choice: Option<&'static str>,
    pub changed: bool,
}

const GRAPHICS_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";
const COMPATIBILITY_KEY: &str =
    r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers";
const NO_FULLSCREEN_OPTIMIZATIONS: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";

impl GameSetting {
    pub const ALL: [Self; 2] = [Self::Graphics, Self::FullscreenOptimizations];

    pub fn title(self) -> &'static str {
        match self {
            Self::Graphics => "Graphics card",
            Self::FullscreenOptimizations => "Fullscreen optimizations",
        }
    }

    /// The choices and their labels. The first is the Windows default.
    pub fn choices(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Graphics => &[
                ("windows", "Windows decides"),
                ("saving", "Power saving"),
                ("performance", "High performance"),
            ],
            Self::FullscreenOptimizations => &[("on", "On"), ("off", "Off")],
        }
    }

    pub fn label(self, choice: &str) -> Option<&'static str> {
        self.choices()
            .iter()
            .find(|(id, _)| *id == choice)
            .map(|(_, label)| *label)
    }

    pub fn subject(self, program: &str) -> String {
        let setting = match self {
            Self::Graphics => "graphics",
            Self::FullscreenOptimizations => "fullscreen",
        };
        format!("game:{setting}:{program}")
    }

    fn resource(self, program: &str) -> Resource {
        let hive = Hive::CurrentUser;
        let name = program.to_owned().into();
        match self {
            Self::Graphics => Resource::RegistryField {
                hive,
                key: GRAPHICS_KEY.into(),
                name,
                field: "GpuPreference".into(),
            },
            Self::FullscreenOptimizations => Resource::Registry {
                hive,
                key: COMPATIBILITY_KEY.into(),
                name,
            },
        }
    }

    pub fn current(self, program: &str, system: &impl System) -> Result<Option<&'static str>> {
        let value = self.read(program, system)?;
        Ok(match self {
            Self::Graphics => match &value {
                Value::Text(number) => match number.as_ref() {
                    "0" => Some("windows"),
                    "1" => Some("saving"),
                    "2" => Some("performance"),
                    _ => None,
                },
                value => value.is_absent().then_some("windows"),
            },
            Self::FullscreenOptimizations => {
                let off = flags(&value)
                    .any(|flag| flag.eq_ignore_ascii_case(NO_FULLSCREEN_OPTIMIZATIONS));
                Some(if off { "off" } else { "on" })
            }
        })
    }

    fn read(self, program: &str, system: &impl System) -> Result<Value> {
        match system.read(&self.resource(program))? {
            Reading::Value(value) => Ok(value),
            Reading::Unavailable(reason) => Err(ViroError::Unsupported { reason }),
        }
    }

    pub fn steps(self, program: &str, choice: &str, system: &impl System) -> Result<Vec<Step>> {
        if self.label(choice).is_none() {
            return Err(ViroError::Unknown { id: choice.into() });
        }
        if !is_program(program) {
            return Err(ViroError::Unsupported {
                reason: "A game must be the full path of an .exe file".into(),
            });
        }
        if self.current(program, system)? == Some(choice) {
            return Ok(Vec::new());
        }
        let before = self.read(program, system)?;
        let after = match self {
            Self::Graphics => match choice {
                "saving" => Value::Text("1".into()),
                "performance" => Value::Text("2".into()),
                _ => Value::Absent,
            },
            Self::FullscreenOptimizations => {
                // Other compatibility options share this text and must stay.
                let mut kept: Vec<String> = flags(&before)
                    .filter(|flag| !flag.eq_ignore_ascii_case(NO_FULLSCREEN_OPTIMIZATIONS))
                    .map(str::to_owned)
                    .collect();
                if choice == "off" {
                    kept.push(NO_FULLSCREEN_OPTIMIZATIONS.into());
                }
                if kept.is_empty() {
                    Value::Absent
                } else {
                    Value::Text(format!("~ {}", kept.join(" ")).into())
                }
            }
        };
        Ok(vec![Step {
            resource: self.resource(program),
            before,
            after,
        }])
    }
}

/// Compatibility options, without the mark that says a person chose them.
fn flags(value: &Value) -> impl Iterator<Item = &str> {
    let text = match value {
        Value::Text(text) => text.as_ref(),
        _ => "",
    };
    text.split_whitespace().filter(|flag| *flag != "~")
}

pub fn is_program(path: &str) -> bool {
    let drive = path.as_bytes();
    drive.len() > 7
        && drive[0].is_ascii_alphabetic()
        && drive[1..3] == *b":\\"
        && path.to_lowercase().ends_with(".exe")
        && !path.contains(['"', ';', '\n', '\r', '\0'])
}

/// The file name without its ending.
pub fn name(program: &str) -> &str {
    let file = program.rsplit('\\').next().unwrap_or(program);
    file.rsplit_once('.').map_or(file, |(name, _)| name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    const GAME: &str = r"C:\Games\Doom\doom.exe";

    #[test]
    fn the_graphics_card_is_chosen_per_program() {
        let fake = Fake::default();
        let setting = GameSetting::Graphics;
        assert_eq!(setting.current(GAME, &fake).unwrap(), Some("windows"));
        assert!(setting.steps(GAME, "windows", &fake).unwrap().is_empty());
        let steps = setting.steps(GAME, "performance", &fake).unwrap();
        assert_eq!(steps[0].after, Value::Text("2".into()));
        fake.set(setting.resource(GAME), Value::Text("7".into()));
        assert_eq!(setting.current(GAME, &fake).unwrap(), None);
    }

    #[test]
    fn other_compatibility_options_survive_both_ways() {
        let fake = Fake::default();
        let setting = GameSetting::FullscreenOptimizations;
        let before = Value::Text("~ RUNASADMIN HIGHDPIAWARE".into());
        fake.set(setting.resource(GAME), before.clone());
        let off = setting.steps(GAME, "off", &fake).unwrap().remove(0);
        assert_eq!(
            off.after,
            Value::Text("~ RUNASADMIN HIGHDPIAWARE DISABLEDXMAXIMIZEDWINDOWEDMODE".into())
        );
        fake.set(setting.resource(GAME), off.after);
        let on = setting.steps(GAME, "on", &fake).unwrap().remove(0);
        assert_eq!(on.after, before);
    }

    #[test]
    fn the_last_option_removes_the_value() {
        let fake = Fake::default();
        let setting = GameSetting::FullscreenOptimizations;
        fake.set(
            setting.resource(GAME),
            Value::Text("~ DISABLEDXMAXIMIZEDWINDOWEDMODE".into()),
        );
        let on = setting.steps(GAME, "on", &fake).unwrap().remove(0);
        assert_eq!(on.after, Value::Absent);
    }

    #[test]
    fn only_full_paths_of_programs_are_accepted() {
        assert!(is_program(GAME));
        for bad in [
            "doom.exe",
            r"C:\Games\doom.bat",
            r"\\server\doom.exe",
            "C:\\a;b\\doom.exe",
        ] {
            assert!(!is_program(bad), "{bad}");
        }
        assert_eq!(name(GAME), "doom");
    }
}
