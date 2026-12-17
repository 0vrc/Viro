use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use viro_core::catalog::{self, PROFILES, Profile, REJECTED, Rejected};
use viro_core::error::Result;
use viro_core::plan::{Approved, Intent, Review};
use viro_core::protocol::RestorePoint;
use viro_core::resource::Scope;
use viro_core::state::TweakState;
use viro_core::tweak::{Place, Tweak};

use super::{SharedBackend, run};
use crate::backend::{Applied, Entry};

/// A tweak with what follows from its entry.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ListedTweak {
    #[serde(flatten)]
    tweak: &'static Tweak,
    place: Place,
    technical_name: String,
}

/// Everything that is the same on every PC.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct Catalog {
    tweaks: Vec<ListedTweak>,
    profiles: &'static [Profile],
    rejected: &'static [Rejected],
}

/// A reviewed change on its way back to be applied.
#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct ToApply {
    administrator: bool,
    approved: Approved,
}

#[derive(Clone, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export))]
pub struct Progress {
    index: usize,
    applied: Applied,
}

#[tauri::command]
pub fn get_catalog() -> Catalog {
    Catalog {
        tweaks: catalog::tweaks()
            .map(|tweak| ListedTweak {
                tweak,
                place: tweak.place(),
                technical_name: tweak.technical_name(),
            })
            .collect(),
        profiles: PROFILES,
        rejected: REJECTED,
    }
}

#[tauri::command]
pub async fn get_states(backend: SharedBackend<'_>) -> Result<Vec<TweakState>> {
    run(backend, |backend| backend.states()).await
}

#[tauri::command]
pub async fn review_changes(
    backend: SharedBackend<'_>,
    intents: Vec<Intent>,
) -> Result<Vec<Review>> {
    run(backend, |backend| backend.review(intents)).await
}

#[tauri::command]
pub async fn apply_changes(
    backend: SharedBackend<'_>,
    changes: Vec<ToApply>,
    progress: Channel<Progress>,
) -> Result<()> {
    run(backend, move |backend| {
        let changes: Vec<(Scope, Approved)> = changes
            .into_iter()
            .map(|change| {
                let scope = if change.administrator {
                    Scope::Machine
                } else {
                    Scope::User
                };
                (scope, change.approved)
            })
            .collect();
        backend.apply(&changes, |index, applied| {
            // The result is in the history even if the window has closed.
            let _ = progress.send(Progress { index, applied });
        })
    })
    .await
}

#[tauri::command]
pub async fn get_history(backend: SharedBackend<'_>) -> Result<Vec<Entry>> {
    run(backend, |backend| backend.history()).await
}

#[tauri::command]
pub async fn create_restore_point(backend: SharedBackend<'_>) -> Result<RestorePoint> {
    run(backend, |backend| backend.create_restore_point()).await
}

#[tauri::command]
pub async fn repair_changes(backend: SharedBackend<'_>) -> Result<()> {
    run(backend, |backend| backend.repair()).await
}
