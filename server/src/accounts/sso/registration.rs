use super::env_value;
use super::http::encode_component;

const REDIRECT_URL_PLACEHOLDER: &str = "{redirect_url}";
const CLIENT_ID_PLACEHOLDER: &str = "{client_id}";

pub fn fill_placeholders(template: &str, client_id: &str, callback_url: Option<&str>) -> Option<String> {
    let mut filled = template.replace(CLIENT_ID_PLACEHOLDER, &encode_component(client_id));
    if filled.contains(REDIRECT_URL_PLACEHOLDER) {
        filled = filled.replace(REDIRECT_URL_PLACEHOLDER, &encode_component(callback_url?));
    }
    Some(filled)
}

pub fn url_from_environment(variable: &str, problems: &mut Vec<String>) -> Option<String> {
    let url = env_value(variable)?;
    if is_web_address(&url) {
        Some(url)
    } else {
        problems.push(format!("{variable} must be an http or https address"));
        None
    }
}

fn is_web_address(url: &str) -> bool {
    let lowercase = url.to_ascii_lowercase();
    let Some(rest) = lowercase.strip_prefix("https://").or_else(|| lowercase.strip_prefix("http://")) else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty() && !url.chars().any(|character| character.is_whitespace() || character.is_control() || matches!(character, '"' | '<' | '>'))
}

#[cfg(test)]
mod tests {
    use super::{fill_placeholders, is_web_address};

    #[test]
    fn fills_registration_placeholders() {
        let template = "https://sso.example.com/registrations?client_id={client_id}&response_type=code&redirect_uri={redirect_url}";
        assert_eq!(
            fill_placeholders(template, "typ serif", Some("https://typst.example.com/api/auth/sso/company/callback")).as_deref(),
            Some("https://sso.example.com/registrations?client_id=typ%20serif&response_type=code&redirect_uri=https%3A%2F%2Ftypst.example.com%2Fapi%2Fauth%2Fsso%2Fcompany%2Fcallback")
        );
        assert_eq!(fill_placeholders(template, "typserif", None), None);
        assert_eq!(
            fill_placeholders("https://example.com/signup", "typserif", None).as_deref(),
            Some("https://example.com/signup")
        );
    }

    #[test]
    fn accepts_only_web_addresses() {
        assert!(is_web_address("https://sso.example.com/realms/main/protocol/openid-connect/registrations?client_id=typserif"));
        assert!(is_web_address("http://localhost:8080/signup"));
        assert!(is_web_address("HTTPS://Example.com"));
        assert!(!is_web_address("javascript:alert(1)"));
        assert!(!is_web_address("https://"));
        assert!(!is_web_address("https:///path"));
        assert!(!is_web_address("ftp://example.com"));
        assert!(!is_web_address("https://example.com/a b"));
    }
}
