use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::Json;

use super::database_error;
use crate::api::access::{self, Needed};
use crate::api::authentication::{authenticate, ApiScope};
use crate::drive::projects::versions::{list_versions, ProjectVersionView};
use crate::AppState;

pub async fn get_project_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<String>,
) -> Result<Json<Vec<ProjectVersionView>>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    access::project(&state, &caller, &project_id, Needed::Edit).await?;
    list_versions(&state, &project_id).await.map(Json).map_err(database_error)
}
