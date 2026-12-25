#[derive(Clone, Copy)]
pub struct VersionAuthor<'a> {
    pub user_id: &'a str,
    pub via_key: Option<&'a str>,
}

impl<'a> VersionAuthor<'a> {
    pub fn person(user_id: &'a str) -> Self {
        Self { user_id, via_key: None }
    }
}
