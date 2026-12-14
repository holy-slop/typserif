pub mod handlers;
mod github;
pub mod ldap;
mod http;
mod identities;
mod linking;
mod oidc;
mod state_cookie;

use std::collections::HashMap;

use tokio::sync::Mutex;

pub use identities::{list_identities, unlink_identity};

#[derive(Clone)]
pub enum ProviderKind {
    Oidc { issuer: String },
    GitHub,
    Ldap,
}

impl ProviderKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Oidc { .. } => "oidc",
            Self::GitHub => "github",
            Self::Ldap => "ldap",
        }
    }
}

#[derive(Clone)]
pub struct ProviderConfig {
    pub id: String,
    pub name: String,
    pub kind: ProviderKind,
    pub client_id: String,
    pub client_secret: String,
    pub scopes: String,
    pub trust_email: bool,
    pub hosted_domain: Option<String>,
    pub secret_in_body: bool,
    pub registration_url: Option<String>,
}

impl ProviderConfig {
    pub fn callback_url(&self) -> Option<String> {
        crate::http::site_url::link(&format!("/api/auth/sso/{}/callback", self.id))
    }

    /// The registration URL with its placeholders filled in, ready to link to.
    pub fn registration_link(&self) -> Option<String> {
        fill_registration_placeholders(self.registration_url.as_deref()?, &self.client_id, self.callback_url().as_deref())
    }
}

const REDIRECT_URL_PLACEHOLDER: &str = "{redirect_url}";
const CLIENT_ID_PLACEHOLDER: &str = "{client_id}";

/// Replaces `{redirect_url}` and `{client_id}` with URL-encoded values. Returns None when
/// the URL asks for the redirect URL but PUBLIC_URL is not set.
fn fill_registration_placeholders(template: &str, client_id: &str, callback_url: Option<&str>) -> Option<String> {
    let mut filled = template.replace(CLIENT_ID_PLACEHOLDER, &http::encode_component(client_id));
    if filled.contains(REDIRECT_URL_PLACEHOLDER) {
        filled = filled.replace(REDIRECT_URL_PLACEHOLDER, &http::encode_component(callback_url?));
    }
    Some(filled)
}

pub struct SsoRegistry {
    providers: Vec<ProviderConfig>,
    problems: Vec<String>,
    /// Defaults from SSO_AUTO_CREATE_ACCOUNTS and SSO_REGISTRATION_PROVIDER, used until
    /// an administrator saves these settings in Site Settings.
    default_auto_create_accounts: bool,
    default_registration_provider: Option<String>,
    discovered: Mutex<HashMap<String, oidc::OidcEndpoints>>,
}

fn env_value(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

fn env_flag(name: &str) -> bool {
    env_value(name).is_some_and(|value| value.eq_ignore_ascii_case("true") || value == "1")
}

fn title_case(id: &str) -> String {
    let mut characters = id.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
}

fn is_valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
}

fn registration_url(variable: &str, problems: &mut Vec<String>) -> Option<String> {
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

fn oidc_provider(id: &str, problems: &mut Vec<String>) -> Option<ProviderConfig> {
    let prefix = format!("OIDC_{}", id.to_uppercase().replace('-', "_"));
    let issuer = env_value(&format!("{prefix}_ISSUER"));
    let client_id = env_value(&format!("{prefix}_CLIENT_ID"));
    let client_secret = env_value(&format!("{prefix}_CLIENT_SECRET"));

    let (Some(issuer), Some(client_id), Some(client_secret)) = (issuer, client_id, client_secret) else {
        problems.push(format!("Provider '{id}' needs {prefix}_ISSUER, {prefix}_CLIENT_ID and {prefix}_CLIENT_SECRET"));
        return None;
    };

    Some(ProviderConfig {
        id: id.to_string(),
        name: env_value(&format!("{prefix}_NAME")).unwrap_or_else(|| title_case(id)),
        kind: ProviderKind::Oidc { issuer: issuer.trim_end_matches('/').to_string() },
        client_id,
        client_secret,
        scopes: env_value(&format!("{prefix}_SCOPES")).unwrap_or_else(|| "openid email profile".to_string()),
        trust_email: env_flag(&format!("{prefix}_TRUST_EMAIL")),
        hosted_domain: None,
        secret_in_body: env_value(&format!("{prefix}_TOKEN_AUTH")).is_some_and(|value| value.eq_ignore_ascii_case("post")),
        registration_url: registration_url(&format!("{prefix}_REGISTRATION_URL"), problems),
    })
}

fn google_provider(problems: &mut Vec<String>) -> Option<ProviderConfig> {
    let client_id = env_value("GOOGLE_CLIENT_ID")?;
    let client_secret = env_value("GOOGLE_CLIENT_SECRET")?;
    Some(ProviderConfig {
        id: "google".to_string(),
        name: "Google".to_string(),
        kind: ProviderKind::Oidc { issuer: "https://accounts.google.com".to_string() },
        client_id,
        client_secret,
        scopes: "openid email profile".to_string(),
        trust_email: false,
        hosted_domain: env_value("GOOGLE_HOSTED_DOMAIN").map(|domain| domain.to_lowercase()),
        secret_in_body: true,
        registration_url: registration_url("GOOGLE_REGISTRATION_URL", problems),
    })
}

fn github_provider(problems: &mut Vec<String>) -> Option<ProviderConfig> {
    let client_id = env_value("GITHUB_CLIENT_ID")?;
    let client_secret = env_value("GITHUB_CLIENT_SECRET")?;
    Some(ProviderConfig {
        id: "github".to_string(),
        name: "GitHub".to_string(),
        kind: ProviderKind::GitHub,
        client_id,
        client_secret,
        scopes: "read:user user:email".to_string(),
        trust_email: false,
        hosted_domain: None,
        secret_in_body: true,
        registration_url: registration_url("GITHUB_REGISTRATION_URL", problems),
    })
}

impl SsoRegistry {
    pub fn from_environment() -> Self {
        let mut providers = Vec::new();
        let mut problems = Vec::new();

        let configured_ids = env_value("OIDC_PROVIDERS").unwrap_or_default();
        for id in configured_ids.split(',').map(|id| id.trim().to_lowercase()).filter(|id| !id.is_empty()) {
            if !is_valid_id(&id) || id == "google" || id == "github" {
                problems.push(format!("'{id}' is not a valid provider name. Use lowercase letters, digits and dashes."));
                continue;
            }
            if let Some(provider) = oidc_provider(&id, &mut problems) {
                providers.push(provider);
            }
        }
        providers.extend(google_provider(&mut problems));
        providers.extend(github_provider(&mut problems));

        let default_registration_provider = env_value("SSO_REGISTRATION_PROVIDER").map(|id| id.to_lowercase()).filter(|id| {
            match providers.iter().find(|provider| provider.id == *id) {
                Some(provider) if provider.registration_url.is_some() => true,
                Some(provider) => {
                    problems.push(format!("SSO_REGISTRATION_PROVIDER names {}, which has no registration URL", provider.name));
                    false
                }
                None => {
                    problems.push(format!("SSO_REGISTRATION_PROVIDER names '{id}', which is not a configured provider"));
                    false
                }
            }
        });

        if !providers.is_empty() && crate::http::site_url::public_url().is_none() {
            problems.push("PUBLIC_URL must be set before single sign-on can be used".to_string());
        }
        for problem in &problems {
            tracing::warn!("Single sign-on: {problem}");
        }

        Self {
            providers,
            problems,
            default_auto_create_accounts: env_flag("SSO_AUTO_CREATE_ACCOUNTS"),
            default_registration_provider,
            discovered: Mutex::new(HashMap::new()),
        }
    }

    pub fn configured_providers(&self) -> impl Iterator<Item = &ProviderConfig> {
        self.providers.iter()
    }

    pub fn usable_providers(&self) -> impl Iterator<Item = &ProviderConfig> {
        let usable = crate::http::site_url::public_url().is_some();
        self.providers.iter().filter(move |_| usable)
    }

    pub fn find(&self, provider_id: &str) -> Option<&ProviderConfig> {
        self.usable_providers().find(|provider| provider.id == provider_id)
    }

    pub fn default_auto_create_accounts(&self) -> bool {
        self.default_auto_create_accounts
    }

    pub fn default_registration_provider(&self) -> Option<&str> {
        self.default_registration_provider.as_deref()
    }

    pub fn has_registration_url(&self, provider_id: &str) -> bool {
        self.providers.iter().any(|provider| provider.id == provider_id && provider.registration_url.is_some())
    }

    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    async fn endpoints(&self, issuer: &str) -> Result<oidc::OidcEndpoints, String> {
        if let Some(endpoints) = self.discovered.lock().await.get(issuer) {
            return Ok(endpoints.clone());
        }
        let endpoints = oidc::discover(issuer).await?;
        self.discovered.lock().await.insert(issuer.to_string(), endpoints.clone());
        Ok(endpoints)
    }
}

#[cfg(test)]
mod tests {
    use super::{fill_registration_placeholders, is_web_address};

    #[test]
    fn fills_registration_placeholders() {
        let template = "https://sso.example.com/registrations?client_id={client_id}&response_type=code&redirect_uri={redirect_url}";
        assert_eq!(
            fill_registration_placeholders(template, "typ serif", Some("https://typst.example.com/api/auth/sso/company/callback")).as_deref(),
            Some("https://sso.example.com/registrations?client_id=typ%20serif&response_type=code&redirect_uri=https%3A%2F%2Ftypst.example.com%2Fapi%2Fauth%2Fsso%2Fcompany%2Fcallback")
        );
        assert_eq!(fill_registration_placeholders(template, "typserif", None), None);
        assert_eq!(
            fill_registration_placeholders("https://example.com/signup", "typserif", None).as_deref(),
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

pub struct ExternalProfile {
    pub subject: String,
    pub email: Option<String>,
    pub email_verified: bool,
    pub can_match_existing_account: bool,
    pub preferred_username: Option<String>,
    pub display_name: Option<String>,
}
