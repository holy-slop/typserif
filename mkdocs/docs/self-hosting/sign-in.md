# Sign-in and single sign-on

![The sign-in page](../assets/previews/login.png)

Out of the box, people sign in with a username or email and a password. You can add:

- **Email codes**: a one-time code sent by email instead of a password. Needs [email](email.md).
- **Google** and **GitHub** sign-in.
- **Single sign-on** with your organization's login, such as Keycloak, Authentik, Authelia, Microsoft Entra or any other OpenID Connect provider.
- **LDAP** or **Active Directory**: people sign in on the normal sign-in page with their directory username or email and password.

Providers are set up with a few lines in `docker-compose.yml`. Turn them on and off later in **Site Settings → Security → Authentication**. See [Sign-in and security](../admin/security.md).

## Before you start

Set `PUBLIC_URL` to the exact address people use, such as `https://typst.example.com`. Providers send people back to this address after they sign in.

Each provider asks for a **redirect URL** (also called a callback URL). For Typserif it is:

```text
https://typst.example.com/api/auth/sso/<provider>/callback
```

Replace `<provider>` with `google`, `github` or the name you give your own provider. **Site Settings → Security → Authentication** shows the exact URL for each provider, ready to copy.

## Google

1. In the [Google Cloud console](https://console.cloud.google.com/), create an **OAuth client ID** of type **Web application**.
2. Add the redirect URL ending in `/api/auth/sso/google/callback`.
3. Add the ID and secret:

    ```bash
    GOOGLE_CLIENT_ID=...
    GOOGLE_CLIENT_SECRET=...
    ```

To only accept accounts from your Google Workspace, add `GOOGLE_HOSTED_DOMAIN=example.com`.

## GitHub

1. On GitHub, open **Settings → Developer settings → OAuth Apps** and create an app.
2. Use the redirect URL ending in `/api/auth/sso/github/callback`.
3. Add the ID and secret:

    ```bash
    GITHUB_CLIENT_ID=...
    GITHUB_CLIENT_SECRET=...
    ```

## Your own provider (OpenID Connect)

Give your provider a short name, such as `company`. Create a client for Typserif in your provider with the redirect URL ending in `/api/auth/sso/company/callback`, then add:

```bash
OIDC_PROVIDERS=company
OIDC_COMPANY_NAME=Company login
OIDC_COMPANY_ISSUER=https://login.example.com/realms/main
OIDC_COMPANY_CLIENT_ID=typserif
OIDC_COMPANY_CLIENT_SECRET=...
```

`OIDC_COMPANY_NAME` is the text on the sign-in button. To add several providers, separate their names with commas, such as `OIDC_PROVIDERS=company,school`, and add a set of lines for each.

??? note "Examples for common providers"

    **Keycloak**: create an OpenID Connect client with **Client authentication** turned on. The issuer looks like `https://sso.example.com/realms/main`.

    **Authentik**: create an OAuth2/OpenID provider and an application that uses it. The issuer is the provider's **OpenID Configuration Issuer**, such as `https://auth.example.com/application/o/typserif`.

    **Authelia**: add a client with the redirect URL and the `openid`, `email` and `profile` scopes. The issuer is your Authelia address. If the client uses `client_secret_post`, also set `OIDC_<NAME>_TOKEN_AUTH=post`.

More options, such as custom scopes, are in the [Settings reference](configuration.md#single-sign-on).

## SAML (Microsoft Entra ID, Okta, ADFS, Shibboleth)

Typserif speaks OpenID Connect, not SAML. To sign in with a SAML provider, put a broker such as Keycloak or Authentik in between: the broker signs people in with SAML and passes them to Typserif with OpenID Connect. Many organizations already run one.

**Keycloak**

1. In your realm, open **Identity providers**, add **SAML v2.0**, and paste the SAML provider's metadata URL. Give Keycloak's **Service provider entity ID** and **Redirect URI** to the SAML provider.
2. Under **Mappers**, map the SAML attributes for email, first name and last name to the matching user attributes.
3. Under **Clients**, create an OpenID Connect client for Typserif with **Client authentication** on and the redirect URL ending in `/api/auth/sso/company/callback`.
4. Optional: set the realm's **Browser flow** so it sends people straight to the SAML provider, through **Identity Provider Redirector** with the provider's alias as the default.
5. Add the client to Typserif as in [Your own provider](#your-own-provider-openid-connect).

**Authentik**

1. Under **Directory → Federation and Social login**, create a **SAML Source** with the provider's metadata, and give the provider Authentik's ACS URL and entity ID.
2. Create an **OAuth2/OpenID Provider** and an **Application** for Typserif, and add the SAML source to the login flow.
3. Add it to Typserif as in [Your own provider](#your-own-provider-openid-connect).

Because the broker confirms the email address it got from your SAML provider, you can add `OIDC_COMPANY_TRUST_EMAIL=true` when you control both.

## LDAP and Active Directory

Point Typserif at your directory:

```bash
LDAP_URL=ldaps://ldap.example.com
LDAP_BASE_DN=ou=people,dc=example,dc=com
LDAP_BIND_DN=cn=typserif,ou=services,dc=example,dc=com
LDAP_BIND_PASSWORD=...
LDAP_NAME=Company
```

People type their directory username or email and password on the normal sign-in page. Typserif finds them with a service account, then checks the password by signing in to the directory as them. Typserif never stores directory passwords.

- Accounts of people who already use Typserif with the same email are connected the first time they sign in this way, if their email is verified.
- New accounts are made only when **Create accounts on first sign-in** is on, as for single sign-on.
- Passwords stored in Typserif keep working, so administrators can still sign in if the directory is down.
- To let only one group in, put it in `LDAP_USER_FILTER`. For Active Directory, see the examples in the [Settings reference](configuration.md#single-sign-on).
- Two-factor sign-in still applies after the directory password.

## Who gets in

When someone signs in with a provider:

1. If they linked that provider before, they are signed in to that account.
2. If their confirmed email matches an existing account whose email is also verified, the provider is linked to it. If that account never verified its email, sign-in is refused until the person resets its password, because someone else may have registered with their address.
3. Otherwise, a new account is made only if **Create accounts on first sign-in** is turned on in **Site Settings → Security → Authentication**, or the provider is the registration provider (see below).

People can link and unlink providers themselves in **Settings → Security**.

Resetting the password of an account with an unverified email, or signing in to it with an email code, removes everything that could sign in to it before: its password, connected accounts, two-factor authentication, app passwords, API keys, devices and sessions. After an email code, people can set a new password in **Settings**.

Without email on the server, an administrator can mark the address as confirmed in **Site Settings → People → Users**. Check first that the account belongs to that person, and give it a temporary password.

To set the starting value of **Create accounts on first sign-in** from the environment, add `SSO_AUTO_CREATE_ACCOUNTS=true`. Once the setting is saved in **Site Settings**, the saved value is used.

## Registration through a provider

People can sign up at your provider instead of in Typserif. Give the provider the address of its sign-up page:

```bash
OIDC_COMPANY_REGISTRATION_URL=https://login.example.com/realms/main/protocol/openid-connect/registrations?client_id={client_id}&response_type=code&scope=openid&redirect_uri={redirect_url}
```

Typserif fills in these placeholders before showing the link:

- `{redirect_url}`: the provider's redirect URL, such as `https://typst.example.com/api/auth/sso/company/callback`.
- `{client_id}`: the provider's client ID.

Both are encoded for use in a URL. With the Keycloak address above, people come back to Typserif after they sign up and are signed in. Leave `state` out of the address: Typserif uses it to tell a sign-up from a normal sign-in.

Google and GitHub use `GOOGLE_REGISTRATION_URL` and `GITHUB_REGISTRATION_URL`.

Then choose the provider under **Registration provider** in **Site Settings → Security → Authentication**, or set `SSO_REGISTRATION_PROVIDER=company`. Once the setting is saved in **Site Settings**, the saved value is used.

While a registration provider is chosen:

- The registration page shows a **Create an account with …** button that opens the sign-up page, even when public registration is off.
- People get a Typserif account the first time they sign in with this provider. Other providers create accounts only when **Create accounts on first sign-in** is on. Allowed email domains still apply.
- The provider must confirm email addresses, or have `OIDC_<NAME>_TRUST_EMAIL=true`. Without a confirmed address no account is made.

## Passwords off

You can turn off passwords for everyone except administrators, so people must use single sign-on or email codes. Administrators can always use their password, so a broken provider can never lock you out. Administrators need [two-factor authentication](../admin/users.md#two-factor-for-administrators) before they can manage users.
