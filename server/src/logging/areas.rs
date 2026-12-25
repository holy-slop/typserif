const AREAS: &[(&str, &str)] = &[
    ("server::compile::tectonic", "LaTeX"),
    ("server::compile::latex", "LaTeX"),
    ("server::compile::preview", "Previews"),
    ("server::compile::light_thumbnails", "Previews"),
    ("server::compile::live", "Live"),
    ("server::compile::lsp", "Editor"),
    ("server::compile::fonts", "Fonts"),
    ("server::compile::warm_up", "Warm-up"),
    ("server::compile", "Typst"),
    ("server::file_storage", "Storage"),
    ("server::accounts", "Accounts"),
    ("server::admin", "Admin"),
    ("server::api", "API"),
    ("server::citations", "Citations"),
    ("server::cluster", "Cluster"),
    ("server::db", "Database"),
    ("server::desktop", "Desktop"),
    ("server::drive", "Drive"),
    ("server::email", "Email"),
    ("server::fonts", "Fonts"),
    ("server::git", "Git"),
    ("server::http", "HTTP"),
    ("server::integrations", "Services"),
    ("server::metrics", "Metrics"),
    ("server::notifications", "Notices"),
    ("server::packages", "Packages"),
    ("server::realtime", "Live"),
    ("server::sharing", "Sharing"),
    ("server::teams", "Teams"),
    ("server::templates", "Templates"),
    ("server::themes", "Themes"),
    ("server::trash", "Trash"),
    ("server", "Server"),
    ("tower_http", "HTTP"),
];

pub fn area(target: &str) -> &str {
    let is_in = |module: &str| target.strip_prefix(module).is_some_and(|rest| rest.is_empty() || rest.starts_with("::"));
    match AREAS.iter().find(|(module, _)| is_in(module)) {
        Some((_, label)) => label,
        None => target.split("::").next().unwrap_or(target),
    }
}

#[cfg(test)]
mod tests {
    use super::area;

    #[test]
    fn modules_get_a_short_name() {
        assert_eq!(area("server"), "Server");
        assert_eq!(area("server::compile::tectonic::sandbox"), "LaTeX");
        assert_eq!(area("server::compile::compiler"), "Typst");
        assert_eq!(area("tower_http::trace::on_response"), "HTTP");
        assert_eq!(area("sqlx::query"), "sqlx");
        assert_eq!(area("server::database_tools"), "Server");
    }
}
