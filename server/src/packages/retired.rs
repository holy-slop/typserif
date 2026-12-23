use sqlx::{Any, Transaction};

use crate::db::sql;
use crate::packages::models::Package;
use crate::AppState;

fn package_name(namespace: &str, name: &str, version: &str) -> String {
    format!("@{namespace}/{name}:{version}")
}

pub async fn is_retired(state: &AppState, namespace: &str, name: &str, version: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_as::<_, (String,)>(sql("SELECT package FROM retired_package_versions WHERE package = $1"))
        .bind(package_name(namespace, name, version))
        .fetch_optional(&state.db)
        .await
        .map(|found| found.is_some())
}

pub async fn retire_versions(transaction: &mut Transaction<'_, Any>, package: &Package) -> Result<(), sqlx::Error> {
    let versions = sqlx::query_as::<_, (String,)>(sql("SELECT version FROM package_versions WHERE package_id = $1"))
        .bind(&package.id)
        .fetch_all(&mut **transaction)
        .await?;
    for (version,) in versions {
        sqlx::query(sql("INSERT INTO retired_package_versions (package) VALUES ($1) ON CONFLICT (package) DO NOTHING"))
            .bind(package_name(&package.namespace, &package.name, &version))
            .execute(&mut **transaction)
            .await?;
    }
    Ok(())
}
