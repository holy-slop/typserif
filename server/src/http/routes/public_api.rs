use axum::{routing::{get, patch, post, put}, Router};

use crate::http::upload_limits;
use crate::{api, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/render", post(api::render::render_handler))
        .route("/typst/render", post(api::render::render_handler))
        .route("/typst/math", post(api::typst::render_math))
        .route("/typst/snippet", post(api::typst::render_snippet))
        .route("/typst/check", post(api::typst::check_document))
        .route("/latex/render", post(api::latex::render_document))
        .route("/latex/math", post(api::latex::render_math))
        .route("/latex/snippet", post(api::latex::render_snippet))
        .route("/latex/check", post(api::latex::check_document))
        .route("/me", get(api::read::account::get_account))
        .route("/storage", get(api::read::account::get_storage))
        .route("/usage", get(api::read::account::get_usage))
        .route("/documents", get(api::read::documents::list_documents).post(api::write::documents::create_document).layer(upload_limits::encoded_uploads()))
        .route("/documents/{id}", get(api::read::documents::get_document))
        .route("/documents/{id}/text", put(api::write::documents::replace_text).patch(api::write::documents::edit_text).layer(upload_limits::encoded_uploads()))
        .route("/documents/{id}/render", post(api::render::stored::render_document))
        .route("/documents/{id}/versions", get(api::read::documents::get_document_versions).post(api::write::documents::save_version))
        .route("/documents/{id}/check", post(api::render::check::check_document).layer(upload_limits::encoded_uploads()))
        .route("/documents/{id}/versions/{version_id}", get(api::read::documents::get_document_version))
        .route("/documents/{id}/versions/{version_id}/restore", post(api::write::documents::restore_version))
        .route("/documents/{id}/comments", get(api::review::comments::list_document_comments).post(api::review::comments::add_document_comment))
        .route("/documents/{id}/suggestions", get(api::review::suggestions::list_document_suggestions).post(api::review::suggestions::add_document_suggestion))
        .route("/comments/{id}", patch(api::review::comments::change).delete(api::review::comments::remove))
        .route("/comments/{id}/replies", post(api::review::comments::add_reply))
        .route("/suggestions/{id}", patch(api::review::suggestions::change))
        .route("/projects", get(api::read::projects::list_projects).post(api::write::projects::create_project))
        .route("/projects/{id}", get(api::read::projects::get_project).patch(api::write::projects::set_entrypoint))
        .route("/projects/{id}/render", post(api::render::stored::render_project))
        .route("/projects/{id}/check", post(api::render::check::check_project).layer(upload_limits::encoded_uploads()))
        .route("/projects/{id}/versions", get(api::read::project_versions::get_project_versions).post(api::write::project_versions::save_version))
        .route("/projects/{id}/versions/{version_id}/restore", post(api::write::project_versions::restore_version))
        .route("/projects/{id}/files/upload", post(api::write::uploads::upload_to_project).layer(upload_limits::file_uploads()))
        .route(
            "/projects/{id}/files/{file_id}",
            get(api::read::projects::get_project_file).patch(api::write::project_files::rename).delete(api::write::project_files::remove),
        )
        .route("/projects/{id}/files", post(api::write::project_files::create_file).layer(upload_limits::encoded_uploads()))
        .route(
            "/projects/{id}/files/{file_id}/text",
            put(api::write::project_files::replace_text).patch(api::write::project_files::edit_text).layer(upload_limits::encoded_uploads()),
        )
        .route("/projects/{id}/comments", get(api::review::comments::list_project_comments))
        .route("/projects/{id}/suggestions", get(api::review::suggestions::list_project_suggestions))
        .route("/projects/{id}/files/{file_id}/comments", post(api::review::comments::add_file_comment))
        .route("/projects/{id}/files/{file_id}/suggestions", post(api::review::suggestions::add_file_suggestion))
        .route("/folders", get(api::read::folders::list_folders))
        .route("/files", get(api::read::files::list_files).post(api::write::uploads::upload_to_drive).layer(upload_limits::file_uploads()))
        .route("/files/{id}", get(api::read::files::get_file))
        .route("/git/import", post(api::git::import_repository))
        .route("/projects/{id}/git/changes", get(api::git::list_changes))
        .route("/projects/{id}/git/pull", post(api::git::pull))
        .route("/projects/{id}/git/push", post(api::git::push))
        .route("/shared", get(api::read::shared::list_shared))
        .route("/search", get(api::read::search::search))
        .route("/templates/create", post(api::write::templates::create_from_template))
        .route("/starred", get(api::read::starred::list_starred))
        .route("/teams", get(api::read::teams::list_teams))
}

pub fn open_routes() -> Router<AppState> {
    Router::new().route("/connect", post(api::connect_codes::connect))
}
