pub mod assets;
pub mod thumbnails;
pub mod versions;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use crate::{
    compile::latex,
    drive::projects::{decode_text_blob, encode_text_blob},
    drive::models::{Document, CreateDocumentRequest},
    AppState,
};
use crate::db::sql;

const DOCUMENT_BY_ID: &str = "SELECT id, owner_id, folder_id, title, CAST(CASE WHEN thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, public_role, created_at, updated_at, language FROM documents WHERE id = $1";
const OWNED_DOCUMENT: &str = "SELECT id, owner_id, folder_id, title, CAST(CASE WHEN thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, public_role, created_at, updated_at, language FROM documents WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL";
const LIVE_DOCUMENT: &str = "SELECT id, owner_id, folder_id, title, CAST(CASE WHEN thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, public_role, created_at, updated_at, language FROM documents WHERE id = $1 AND deleted_at IS NULL";

pub async fn stored_content(state: &AppState, document_id: &str) -> Option<Vec<u8>> {
    sqlx::query_as::<_, (Option<Vec<u8>>,)>(sql("SELECT content FROM documents WHERE id = $1"))
        .bind(document_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .and_then(|(content,)| content)
}

pub async fn saved_text(state: &AppState, document_id: &str) -> String {
    decode_text_blob(&stored_content(state, document_id).await.unwrap_or_default())
}

#[derive(serde::Deserialize)]
pub struct ListDocsQuery {
    pub folder_id: Option<String>,
}

pub async fn list_shared_documents(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Document>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let docs = sqlx::query_as::<_, Document>(
        sql("SELECT d.id, d.owner_id, d.folder_id, d.title, CAST(CASE WHEN d.thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, \
         d.public_role, d.created_at, d.updated_at, d.language, c.role as effective_role \
         FROM documents d \
         INNER JOIN collaborators c ON c.document_id = d.id AND c.user_id = $1 \
         WHERE d.deleted_at IS NULL ORDER BY d.updated_at DESC")
    )
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(docs))
}

pub async fn list_documents(
    axum::extract::Query(query): axum::extract::Query<ListDocsQuery>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Document>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let docs = if let Some(folder_id) = query.folder_id {
        crate::sharing::access::require_folder_access(&state, &folder_id, &user_id).await?;
        sqlx::query_as::<_, Document>(
            sql("SELECT id, owner_id, folder_id, title, CAST(CASE WHEN thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, public_role, created_at, updated_at, language, CAST(COALESCE(LENGTH(content), 0) AS BIGINT) AS size_bytes FROM documents WHERE folder_id = $1 AND owner_id = (SELECT f.owner_id FROM folders f WHERE f.id = $2) AND deleted_at IS NULL ORDER BY updated_at DESC")
        )
        .bind(&folder_id)
        .bind(&folder_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?
    } else {
        sqlx::query_as::<_, Document>(
            sql("SELECT id, owner_id, folder_id, title, CAST(CASE WHEN thumbnail_svg IS NULL THEN 0 ELSE 1 END AS BIGINT) AS has_thumbnail, public_role, created_at, updated_at, language, CAST(COALESCE(LENGTH(content), 0) AS BIGINT) AS size_bytes FROM documents WHERE owner_id = $1 AND folder_id IS NULL AND deleted_at IS NULL ORDER BY updated_at DESC")
        )
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?
    };

    Ok(Json(docs))
}

/// The folder a drawing made from the editor of `for_document_id` or `for_project_id` goes in, if one is named.
/// Compiles look drawings up among the item owner's drawings, so a drawing for someone else's item goes beside that item
/// (which takes a folder share that lets the user create there). A drawing for the user's own item stays at the top level.
async fn drawing_home(state: &AppState, payload: &CreateDocumentRequest, user_id: &str) -> Result<Option<Option<String>>, (StatusCode, String)> {
    let user = Some(user_id.to_string());
    let (owner_id, folder_id, can_edit) = if let Some(document_id) = &payload.for_document_id {
        let (document, role) = crate::sharing::access::document_role(state, document_id, &user)
            .await
            .ok_or((StatusCode::NOT_FOUND, "Document not found".to_string()))?;
        (document.owner_id, document.folder_id, role.can_edit())
    } else if let Some(project_id) = &payload.for_project_id {
        let (project, role) = crate::drive::projects::project_role(state, project_id, &user)
            .await
            .ok_or((StatusCode::NOT_FOUND, "Project not found".to_string()))?;
        (project.owner_id, project.folder_id, crate::drive::projects::can_edit_role(&role))
    } else {
        return Ok(None);
    };
    if !can_edit {
        return Err(crate::sharing::access::forbidden());
    }
    if owner_id == user_id {
        return Ok(Some(None));
    }
    match folder_id {
        Some(folder_id) => Ok(Some(Some(folder_id))),
        None => Err((StatusCode::FORBIDDEN, "Only the owner can add drawings here. Ask them to share its folder with you and let you add files.".to_string())),
    }
}

#[axum::debug_handler]
pub async fn create_document(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Json(payload): Json<CreateDocumentRequest>,
) -> Result<Json<Document>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    let language = latex::parse_language(payload.language.as_deref())?;
    let folder_id = match drawing_home(&state, &payload, &user_id).await? {
        Some(folder_id) if language == latex::DRAWING_LANGUAGE => folder_id,
        _ => payload.folder_id.clone(),
    };
    let owner_id = crate::sharing::access::owner_for_new_item(&state, &folder_id, &user_id).await?;

    let doc_id = Uuid::new_v4().to_string();

    let content = match payload.content.as_deref() {
        Some(file) if language == latex::DRAWING_LANGUAGE => {
            crate::drive::drawings::state_from_file(file).map_err(|message| (StatusCode::BAD_REQUEST, message))?
        }
        initial_text => encode_text_blob(initial_text.unwrap_or(latex::starter_text(language))),
    };
    crate::accounts::storage::ensure_room(&state, &owner_id, content.len() as i64).await?;
    let title = if language == latex::DRAWING_LANGUAGE {
        crate::drive::drawing_names::free_title(&state, &owner_id, folder_id.as_deref(), &payload.title).await
    } else {
        payload.title.clone()
    };

    sqlx::query(sql("INSERT INTO documents (id, owner_id, folder_id, title, content, language) VALUES ($1, $2, $3, $4, $5, $6)"))
    .bind(&doc_id)
    .bind(&owner_id)
    .bind(&folder_id)
    .bind(&title)
    .bind(&content)
    .bind(language)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let doc = sqlx::query_as::<_, Document>(sql(DOCUMENT_BY_ID))
    .bind(&doc_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    crate::integrations::webhooks::emit(&state, &doc.owner_id, "created", crate::integrations::webhooks::EventDetails {
        item_kind: "document",
        item_id: doc.id.clone(),
        actor_id: user_id.clone(),
        text: None,
    });
    Ok(Json(doc))
}

pub async fn get_document(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
) -> Result<Json<Document>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());

    let (mut doc, role) = crate::sharing::access::document_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    doc.effective_role = Some(role.as_str().to_string());
    Ok(Json(doc))
}

pub async fn update_document(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    Json(payload): Json<crate::drive::models::UpdateDocumentRequest>,
) -> Result<Json<Document>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let not_found = || (StatusCode::NOT_FOUND, "Document not found".to_string());
    let mut doc = sqlx::query_as::<_, Document>(sql(LIVE_DOCUMENT))
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?
    .ok_or_else(not_found)?;
    let only_renaming = payload.folder_id.is_none() && payload.public_role.is_none();
    crate::sharing::access::require_rename_access(&state, doc.folder_id.as_deref(), &doc.owner_id, &user_id, only_renaming, not_found()).await?;
    let owner_id = doc.owner_id.clone();

    if let Some(new_title) = payload.title {
        doc.title = new_title;
    }
    if let Some(new_folder_id) = payload.folder_id {
        crate::sharing::access::require_owned_folder(&state, &Some(new_folder_id.clone()), &user_id).await?;
        if new_folder_id.is_empty() {
            doc.folder_id = None;
        } else {
            doc.folder_id = Some(new_folder_id);
        }
    }
    if let Some(new_public_role) = payload.public_role {
        doc.public_role = crate::sharing::links::parse_public_role(&new_public_role)?;
    }
    let is_drawing = latex::is_drawing(&doc);
    if is_drawing {
        crate::drive::drawing_names::require_free(&state, &owner_id, doc.folder_id.as_deref(), &doc.title, Some(&doc.id)).await?;
    }

    sqlx::query(sql("UPDATE documents SET title = $1, folder_id = $2, public_role = $3, updated_at = $4 WHERE id = $5 AND owner_id = $6"))
    .bind(&doc.title)
    .bind(&doc.folder_id)
    .bind(&doc.public_role)
    .bind(crate::db::timestamp_now())
    .bind(&id)
    .bind(&owner_id)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let doc = sqlx::query_as::<_, Document>(sql(OWNED_DOCUMENT))
    .bind(&id)
    .bind(&owner_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    crate::sharing::access::revalidate_resource(&state, crate::sharing::access::Resource::Document(id.clone())).await;
    if is_drawing {
        crate::compile::live::changes::drawing_changed(&state, &doc.owner_id).await;
    }

    Ok(Json(doc))
}

pub async fn delete_document(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    session: Option<axum::Extension<crate::accounts::sessions::ActiveSession>>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    let deleted_by = session.map(|axum::Extension(active)| active.user_id).unwrap_or_else(|| user_id.clone());
    crate::trash::move_to_trash_as(&state, crate::trash::TrashKind::Document, &id, &user_id, &deleted_by).await?;

    Ok(StatusCode::NO_CONTENT)
}
