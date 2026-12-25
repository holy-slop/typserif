use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;
use yrs::sync::Awareness;
use yrs::updates::decoder::Decode;
use yrs::{Doc, GetString, ReadTxn, StateVector, Text, Transact, Update};

use crate::realtime::relay;
use crate::AppState;

pub const TEXT_NAME: &str = "typst";

pub struct TextChange {
    pub start: usize,
    pub end: usize,
    pub insert: String,
}

pub type LiveDocuments = HashMap<String, Arc<RwLock<Awareness>>>;

pub fn document_room(document_id: &str) -> String {
    document_id.to_string()
}

pub fn project_file_room(project_id: &str, file_id: &str) -> String {
    format!("project:{project_id}:{file_id}")
}

pub async fn register(state: &AppState, room_id: &str, awareness: Arc<RwLock<Awareness>>) {
    state.live_documents.lock().await.insert(room_id.to_string(), awareness);
}

pub async fn unregister(state: &AppState, room_id: &str) {
    state.live_documents.lock().await.remove(room_id);
}

pub async fn room(state: &AppState, room_id: &str) -> Option<Arc<RwLock<Awareness>>> {
    state.live_documents.lock().await.get(room_id).cloned()
}

fn text_of(doc: &Doc) -> String {
    let transaction = doc.transact();
    transaction.get_text(TEXT_NAME).map(|text| text.get_string(&transaction)).unwrap_or_default()
}

pub async fn all_rooms(state: &AppState) -> Vec<String> {
    state.live_documents.lock().await.keys().cloned().collect()
}

pub async fn open_rooms(state: &AppState, room_id: &str, project_id: Option<&str>) -> Vec<String> {
    let Some(project_id) = project_id else {
        return vec![room_id.to_string()];
    };
    let prefix = format!("project:{project_id}:");
    let mut rooms: Vec<String> = state.live_documents.lock().await.keys().filter(|room| room.starts_with(&prefix)).cloned().collect();
    if !rooms.iter().any(|room| room == room_id) {
        rooms.push(room_id.to_string());
    }
    rooms
}

pub async fn live_text(state: &AppState, room_id: &str) -> Option<String> {
    let awareness = room(state, room_id).await?;
    let awareness = awareness.read().await;
    Some(text_of(awareness.doc()))
}

fn changed_range(current: &str, replacement: &str) -> (usize, usize, usize) {
    let mut prefix = current
        .bytes()
        .zip(replacement.bytes())
        .take_while(|(left, right)| left == right)
        .count();
    while !current.is_char_boundary(prefix) || !replacement.is_char_boundary(prefix) {
        prefix -= 1;
    }

    let maximum_suffix = (current.len() - prefix).min(replacement.len() - prefix);
    let mut suffix = current
        .bytes()
        .rev()
        .zip(replacement.bytes().rev())
        .take(maximum_suffix)
        .take_while(|(left, right)| left == right)
        .count();
    while !current.is_char_boundary(current.len() - suffix) || !replacement.is_char_boundary(replacement.len() - suffix) {
        suffix -= 1;
    }

    (prefix, current.len() - prefix - suffix, replacement.len() - suffix)
}

fn apply_replacement(doc: &Doc, replacement: &str) -> bool {
    let text = doc.get_or_insert_text(TEXT_NAME);
    let mut transaction = doc.transact_mut();
    let current = text.get_string(&transaction);
    if current == replacement {
        return false;
    }

    let (start, removed_length, replacement_end) = changed_range(&current, replacement);
    if removed_length > 0 {
        text.remove_range(&mut transaction, start as u32, removed_length as u32);
    }
    if replacement_end > start {
        text.insert(&mut transaction, start as u32, &replacement[start..replacement_end]);
    }
    true
}

pub fn replacement_change(current: &str, replacement: &str) -> Option<TextChange> {
    if current == replacement {
        return None;
    }
    let (start, removed_length, replacement_end) = changed_range(current, replacement);
    Some(TextChange { start, end: start + removed_length, insert: replacement[start..replacement_end].to_string() })
}

fn apply_planned_changes<E>(doc: &Doc, plan: impl FnOnce(&str) -> Result<Vec<TextChange>, E>) -> Result<bool, E> {
    let text = doc.get_or_insert_text(TEXT_NAME);
    let mut transaction = doc.transact_mut();
    let mut changes = plan(&text.get_string(&transaction))?;
    changes.sort_by_key(|change| std::cmp::Reverse(change.start));
    for change in &changes {
        if change.end > change.start {
            text.remove_range(&mut transaction, change.start as u32, (change.end - change.start) as u32);
        }
        if !change.insert.is_empty() {
            text.insert(&mut transaction, change.start as u32, &change.insert);
        }
    }
    Ok(!changes.is_empty())
}

pub async fn change_open_text<E>(
    state: &AppState,
    room_id: &str,
    plan: impl FnOnce(&str) -> Result<Vec<TextChange>, E>,
) -> Option<Result<Vec<u8>, E>> {
    let awareness = room(state, room_id).await?;
    let (update, encoded) = {
        let awareness = awareness.write().await;
        let doc = awareness.doc();
        let state_before = doc.transact().state_vector();
        let changed = match apply_planned_changes(doc, plan) {
            Ok(changed) => changed,
            Err(problem) => return Some(Err(problem)),
        };
        let transaction = doc.transact();
        let update = changed.then(|| transaction.encode_diff_v1(&state_before));
        (update, transaction.encode_state_as_update_v1(&StateVector::default()))
    };
    if let Some(update) = update {
        relay::publish_update(state, room_id, update);
    }
    Some(Ok(encoded))
}

pub fn change_stored_text<E>(stored: Option<&[u8]>, plan: impl FnOnce(&str) -> Result<Vec<TextChange>, E>) -> Result<Vec<u8>, E> {
    let doc = Doc::new();
    if let Some(update) = stored.and_then(|bytes| Update::decode_v1(bytes).ok()) {
        doc.transact_mut().apply_update(update);
    }
    apply_planned_changes(&doc, plan)?;
    let encoded = doc.transact().encode_state_as_update_v1(&StateVector::default());
    Ok(encoded)
}

pub async fn merge_into_open_document(state: &AppState, room_id: &str, content: &[u8]) {
    if let Some(awareness) = room(state, room_id).await {
        let awareness = awareness.write().await;
        if let Ok(update) = Update::decode_v1(content) {
            awareness.doc().transact_mut().apply_update(update);
        }
    }
    relay::publish_update(state, room_id, content.to_vec());
}

pub async fn current_state(state: &AppState, room_id: &str, stored: Option<&[u8]>) -> Vec<u8> {
    let Some(awareness) = room(state, room_id).await else {
        return stored.unwrap_or_default().to_vec();
    };
    let awareness = awareness.read().await;
    let encoded = awareness.doc().transact().encode_state_as_update_v1(&StateVector::default());
    encoded
}

pub fn merge_text_into_blob(stored: Option<&[u8]>, replacement: &str) -> Vec<u8> {
    let doc = Doc::new();
    if let Some(update) = stored.and_then(|bytes| Update::decode_v1(bytes).ok()) {
        doc.transact_mut().apply_update(update);
    }
    apply_replacement(&doc, replacement);
    let encoded = doc.transact().encode_state_as_update_v1(&StateVector::default());
    encoded
}

pub async fn replace_text(state: &AppState, room_id: &str, replacement: &str) -> bool {
    let Some(awareness) = room(state, room_id).await else {
        return false;
    };
    let update = {
        let awareness = awareness.write().await;
        let doc = awareness.doc();
        let state_before = doc.transact().state_vector();
        if !apply_replacement(doc, replacement) {
            return true;
        }
        let difference = doc.transact().encode_diff_v1(&state_before);
        difference
    };
    relay::publish_update(state, room_id, update);
    true
}

pub async fn store_text(state: &AppState, room_id: &str, stored: Option<&[u8]>, replacement: &str) -> Vec<u8> {
    if replace_text(state, room_id, replacement).await {
        if let Some(awareness) = room(state, room_id).await {
            let awareness = awareness.read().await;
            let encoded = awareness.doc().transact().encode_state_as_update_v1(&StateVector::default());
            return encoded;
        }
    }
    merge_text_into_blob(stored, replacement)
}

#[cfg(test)]
mod tests {
    use yrs::{Doc, Text, Transact};

    use super::{change_stored_text, text_of, TextChange, TEXT_NAME};
    use crate::drive::projects::{decode_text_blob, encode_text_blob};

    #[test]
    fn reads_text_while_another_reader_holds_the_document() {
        let doc = Doc::new();
        let text = doc.get_or_insert_text(TEXT_NAME);
        text.insert(&mut doc.transact_mut(), 0, "= Title");
        let _sync_reply = doc.transact();
        assert_eq!(text_of(&doc), "= Title");
    }


    #[test]
    fn stored_text_takes_several_changes_at_once() {
        let stored = encode_text_blob("one two three");
        let changed = change_stored_text::<()>(Some(&stored), |_| {
            Ok(vec![
                TextChange { start: 0, end: 3, insert: "1".to_string() },
                TextChange { start: 8, end: 13, insert: "3".to_string() },
            ])
        });
        assert_eq!(decode_text_blob(&changed.unwrap()), "1 two 3");
    }

    #[test]
    fn a_refused_change_leaves_nothing_behind() {
        assert_eq!(change_stored_text(None, |_| Err("refused")).unwrap_err(), "refused");
    }
}
