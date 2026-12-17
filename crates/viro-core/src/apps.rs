//! Apps that come with Windows and can be removed safely. VIRO offers nothing
//! that is not on this list, which is how it protects the rest.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct App {
    /// The package family, which is the same on every PC.
    pub family: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    /// What stops working without it.
    pub loss: &'static str,
}

/// An app from the list that is on this PC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct InstalledApp {
    #[serde(flatten)]
    pub app: &'static App,
    pub version: String,
}

const NOTHING: &str = "Only the app itself.";

macro_rules! apps {
    ($($family:literal, $title:literal, $detail:literal, $loss:expr;)*) => {
        &[$(App { family: $family, title: $title, detail: $detail, loss: $loss }),*]
    };
}

pub const APPS: &[App] = apps![
    "Clipchamp.Clipchamp_yxz26nhyzhsrt", "Clipchamp", "Video editor.", "Projects saved only in the app.";
    "Microsoft.549981C3F5F10_8wekyb3d8bbwe", "Cortana", "The retired voice assistant.", NOTHING;
    "Microsoft.BingNews_8wekyb3d8bbwe", "News", "News from Microsoft Start.", NOTHING;
    "Microsoft.BingSearch_8wekyb3d8bbwe", "Bing Search", "Adds web results to Windows search.", "Web results in Start.";
    "Microsoft.BingWeather_8wekyb3d8bbwe", "Weather", "Weather forecasts.", NOTHING;
    "Microsoft.Copilot_8wekyb3d8bbwe", "Copilot", "Microsoft's assistant app.", "The assistant. The Copilot key opens search instead.";
    "Microsoft.GamingApp_8wekyb3d8bbwe", "Xbox", "The store and library for Game Pass.", "Installing and starting Game Pass games.";
    "Microsoft.GetHelp_8wekyb3d8bbwe", "Get Help", "Microsoft's support app.", "Some Windows troubleshooters, which open here.";
    "Microsoft.Getstarted_8wekyb3d8bbwe", "Tips", "Introduces Windows features.", NOTHING;
    "Microsoft.Microsoft3DViewer_8wekyb3d8bbwe", "3D Viewer", "Shows 3D models.", NOTHING;
    "Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe", "Microsoft 365", "Opens Office online and shows offers.", "The shortcut to Office online. Installed Office programs keep working.";
    "Microsoft.MicrosoftSolitaireCollection_8wekyb3d8bbwe", "Solitaire Collection", "Card games with adverts.", "Progress that is not saved to an account.";
    "Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe", "Sticky Notes", "Notes on the desktop.", "Notes that are not synced to an account.";
    "Microsoft.MixedReality.Portal_8wekyb3d8bbwe", "Mixed Reality Portal", "For retired Windows VR headsets.", "Windows Mixed Reality headsets.";
    "Microsoft.OutlookForWindows_8wekyb3d8bbwe", "Outlook (new)", "Mail and calendar.", "Mail in this app. Classic Outlook keeps working.";
    "Microsoft.People_8wekyb3d8bbwe", "People", "Contacts.", NOTHING;
    "Microsoft.PowerAutomateDesktop_8wekyb3d8bbwe", "Power Automate", "Automates tasks.", "Automations you made with it.";
    "Microsoft.SkypeApp_kzf8qxf38zg5c", "Skype", "The retired calling app.", NOTHING;
    "Microsoft.Todos_8wekyb3d8bbwe", "Microsoft To Do", "Task lists.", "The app. Lists stay in your Microsoft account.";
    "Microsoft.Windows.DevHome_8wekyb3d8bbwe", "Dev Home", "A dashboard for developers.", NOTHING;
    "Microsoft.WindowsAlarms_8wekyb3d8bbwe", "Clock", "Alarms, timers and focus sessions.", "Alarms and the focus timer.";
    "Microsoft.WindowsFeedbackHub_8wekyb3d8bbwe", "Feedback Hub", "Sends feedback to Microsoft.", NOTHING;
    "Microsoft.WindowsMaps_8wekyb3d8bbwe", "Maps", "The retired maps app.", NOTHING;
    "Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe", "Sound Recorder", "Records from a microphone.", "The app. Recordings stay in your Documents folder.";
    "Microsoft.XboxGamingOverlay_8wekyb3d8bbwe", "Game Bar", "The Win+G overlay for recording and widgets.", "Recording and Win+G. Windows may ask to install it again. AMD X3D processors use it to pick cores.";
    "Microsoft.YourPhone_8wekyb3d8bbwe", "Phone Link", "Connects your phone.", "Phone messages and calls on this PC.";
    "Microsoft.ZuneMusic_8wekyb3d8bbwe", "Media Player", "Plays music and video.", "The Windows player for music and video.";
    "Microsoft.ZuneVideo_8wekyb3d8bbwe", "Films & TV", "Plays video and rentals.", "Films bought from Microsoft, which play only here.";
    "Microsoft.windowscommunicationsapps_8wekyb3d8bbwe", "Mail and Calendar", "The retired mail app.", "Mail that is stored only in the app.";
    "MicrosoftCorporationII.MicrosoftFamily_8wekyb3d8bbwe", "Microsoft Family Safety", "Parental controls.", "Managing family limits on this PC.";
    "MicrosoftCorporationII.QuickAssist_8wekyb3d8bbwe", "Quick Assist", "Lets someone help you remotely.", "Remote help through Quick Assist.";
    "MSTeams_8wekyb3d8bbwe", "Microsoft Teams", "Chat and meetings.", "Teams meetings on this PC.";
    "SpotifyAB.SpotifyMusic_zpdnekdrzrea0", "Spotify", "Music. Some PCs come with it.", "Downloaded songs.";
];

pub fn find(family: &str) -> Option<&'static App> {
    APPS.iter().find(|app| app.family == family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_windows_needs_can_be_offered() {
        const NEEDED: [&str; 14] = [
            "WindowsStore",
            "StorePurchaseApp",
            "DesktopAppInstaller",
            "SecHealthUI",
            "WindowsTerminal",
            "VCLibs",
            "NET.Native",
            "UI.Xaml",
            "WindowsAppRuntime",
            "WebExperience",
            "ShellExperienceHost",
            "StartMenuExperienceHost",
            "XboxIdentityProvider",
            "GamingServices",
        ];
        for app in APPS {
            let family = app.family.to_lowercase();
            for needed in NEEDED {
                assert!(!family.contains(&needed.to_lowercase()), "{}", app.family);
            }
            assert!(!app.loss.is_empty());
        }
    }

    #[test]
    fn families_are_unique_and_complete() {
        for app in APPS {
            let (name, publisher) = app.family.rsplit_once('_').unwrap();
            assert!(!name.is_empty() && publisher.len() == 13, "{}", app.family);
            assert_eq!(find(app.family), Some(app));
            let same = APPS.iter().filter(|other| other.family == app.family);
            assert_eq!(same.count(), 1);
        }
    }
}
