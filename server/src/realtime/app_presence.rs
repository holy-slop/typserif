use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::{live_documents, relay};
use crate::security::hashing::sha256_hex;
use crate::AppState;

const SHOWN_AFTER_EDIT: Duration = Duration::from_secs(60);
const RENEW_EVERY: Duration = Duration::from_secs(10);
const COLORS: [&str; 5] = ["#7c5cff", "#0ea5a4", "#e0559b", "#d97706", "#2f7de1"];
const NO_STATE: &str = "null";

#[derive(Clone)]
pub struct AppEdit {
    pub key_id: String,
    pub key_name: String,
    pub room_id: String,
    pub project_id: Option<String>,
    pub file_id: Option<String>,
    pub cursor: Option<Value>,
}

struct ShownApp {
    edit: AppEdit,
    edited_at: Instant,
}

type Place = (String, u64);

static SHOWN_APPS: LazyLock<Mutex<HashMap<Place, ShownApp>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static LAST_CLOCK: AtomicU32 = AtomicU32::new(0);

fn shown_apps() -> MutexGuard<'static, HashMap<Place, ShownApp>> {
    SHOWN_APPS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn following_clock(last: u32) -> u32 {
    let seconds = chrono::Utc::now().timestamp() as u32;
    seconds.max(last.saturating_add(1))
}

fn next_clock() -> u32 {
    let previous = LAST_CLOCK.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |last| Some(following_clock(last)));
    following_clock(previous.unwrap_or_default())
}

impl AppEdit {
    fn client_id(&self) -> u64 {
        u64::from_str_radix(&sha256_hex(self.key_id.as_bytes())[..8], 16).unwrap_or_default()
    }

    fn place(&self) -> Place {
        (self.project_id.clone().unwrap_or_else(|| self.room_id.clone()), self.client_id())
    }

    fn state_in(&self, room_id: &str) -> String {
        let client_id = self.client_id();
        let identity = format!("app:{client_id}");
        let color = COLORS[client_id as usize % COLORS.len()];
        let cursor = self.cursor.as_ref().filter(|_| room_id == self.room_id);
        json!({
            "user": {
                "id": identity,
                "name": self.key_name,
                "color": color,
                "colorLight": format!("{color}33"),
                "avatar": null,
                "session": identity,
                "isApp": true,
            },
            "activeFile": self.file_id,
            "editingMode": "editing",
            "cursor": cursor.map(|position| json!({ "anchor": position, "head": position })),
        })
        .to_string()
    }

    async fn announce(&self, state: &AppState, present: bool) {
        let clock = next_clock();
        for room in live_documents::open_rooms(state, &self.room_id, self.project_id.as_deref()).await {
            let presence = if present { self.state_in(&room) } else { NO_STATE.to_string() };
            relay::share_presence(state, &room, self.client_id(), clock, presence).await;
        }
    }
}

fn edit_to_renew(place: &Place) -> Option<(AppEdit, bool)> {
    let mut apps = shown_apps();
    let app = apps.get(place)?;
    if app.edited_at.elapsed() < SHOWN_AFTER_EDIT {
        return Some((app.edit.clone(), true));
    }
    apps.remove(place).map(|app| (app.edit, false))
}

async fn keep_showing(state: AppState, place: Place) {
    loop {
        tokio::time::sleep(RENEW_EVERY).await;
        let Some((edit, present)) = edit_to_renew(&place) else {
            return;
        };
        edit.announce(&state, present).await;
        if !present {
            return;
        }
    }
}

pub async fn show_edit(state: &AppState, edit: AppEdit) {
    let place = edit.place();
    let previous = shown_apps().insert(place.clone(), ShownApp { edit: edit.clone(), edited_at: Instant::now() });
    edit.announce(state, true).await;
    if previous.is_none() {
        tokio::spawn(keep_showing(state.clone(), place));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit() -> AppEdit {
        AppEdit {
            key_id: "key".to_string(),
            key_name: "Robot".to_string(),
            room_id: "project:p:one".to_string(),
            project_id: Some("p".to_string()),
            file_id: Some("one".to_string()),
            cursor: Some(json!({ "tname": "typst", "assoc": -1 })),
        }
    }

    #[test]
    fn the_cursor_is_only_shown_in_the_edited_file() {
        let edited: Value = serde_json::from_str(&edit().state_in("project:p:one")).unwrap();
        assert_eq!(edited["cursor"]["head"]["tname"], "typst");
        let other: Value = serde_json::from_str(&edit().state_in("project:p:two")).unwrap();
        assert!(other["cursor"].is_null());
        assert_eq!(other["activeFile"], "one");
        assert_eq!(other["user"]["name"], "Robot");
    }

    #[test]
    fn clocks_always_go_up() {
        let first = next_clock();
        assert!(next_clock() > first);
    }
}
