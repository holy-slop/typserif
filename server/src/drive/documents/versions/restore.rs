use axum::http::StatusCode;

use super::history::{current_snapshot, find_version, is_drawing, save_version, NewVersion, KIND_AUTO, KIND_RESTORE};
use super::{internal_error, VersionAuthor};
use crate::db::sql;
use crate::realtime::live_documents;
use crate::AppState;

pub async fn restore(state: &AppState, document_id: &str, version_id: &str, author: VersionAuthor<'_>) -> Result<(), (StatusCode, String)> {
    let version = find_version(state, document_id, version_id)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Version not found".to_string()))?;

    if let Some(current) = current_snapshot(state, document_id).await {
        let backup = NewVersion { document_id, author, content: &current, kind: KIND_AUTO, label: Some("Before restoring an older version") };
        save_version(state, backup).await.map_err(internal_error)?;
    }

    let restored_content = if is_drawing(state, document_id).await {
        crate::drive::drawings::restore(state, document_id, &version.content)
            .await
            .map_err(|message| (StatusCode::BAD_REQUEST, message))?
    } else {
        let stored = crate::drive::documents::stored_content(state, document_id).await;
        let room = live_documents::document_room(document_id);
        live_documents::store_text(state, &room, stored.as_deref(), &version.content).await
    };
    sqlx::query(sql("UPDATE documents SET content = $1, updated_at = $2 WHERE id = $3"))
        .bind(restored_content)
        .bind(crate::db::timestamp_now())
        .bind(document_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    crate::drive::activity::mark_document_edited(state, document_id, Some(author.user_id)).await;

    let restored_label = format!("Restored from {}", version.created_at.get(..16).unwrap_or(&version.created_at));
    let restored = NewVersion { document_id, author, content: &version.content, kind: KIND_RESTORE, label: Some(&restored_label) };
    save_version(state, restored).await.map_err(internal_error)?;
    Ok(())
}
