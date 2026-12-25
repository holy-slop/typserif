use axum::http::StatusCode;

use crate::accounts::{passwords, sessions, two_factor};
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const ACCESS_RECORDS: [&str; 5] = [
    "DELETE FROM app_passwords WHERE user_id = $1",
    "DELETE FROM api_keys WHERE user_id = $1",
    "DELETE FROM api_connect_codes WHERE user_id = $1",
    "DELETE FROM desktop_link_codes WHERE user_id = $1",
    "DELETE FROM pending_sign_ins WHERE user_id = $1",
];

pub async fn revoke_access(state: &AppState, user_id: &str) -> Result<u64, ApiError> {
    for statement in ACCESS_RECORDS {
        sqlx::query(sql(statement))
            .bind(user_id)
            .execute(&state.db)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    let ended_sessions = sessions::end_all_sessions(state, user_id, None).await?;
    crate::sharing::access::revoke_user_sessions(state, user_id).await;
    crate::desktop::tokens::revoke_all_devices(state, user_id).await.map_err(crate::http::server_errors::hidden)?;
    Ok(ended_sessions)
}

pub async fn clear_unverified_sign_in_methods(state: &AppState, user_id: &str) -> Result<(), ApiError> {
    sqlx::query(sql(
        "UPDATE users SET password_hash = $1, password_change_required = 0, temporary_password_expires_at = NULL WHERE id = $2",
    ))
    .bind(passwords::NO_PASSWORD)
    .bind(user_id)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;
    sqlx::query(sql("DELETE FROM user_identities WHERE user_id = $1"))
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    two_factor::turn_off(state, user_id).await?;
    revoke_access(state, user_id).await?;
    Ok(())
}
