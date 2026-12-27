use aether::prelude::*;
use aether::security::CookieSigner;

/// Security primitives example (optional feature: `security`).
///
/// Demonstrates signed cookies: the server signs a value with an HMAC key and later
/// verifies it. Tampered or foreign cookies fail verification (the handler gets None).
/// The payload is NOT encrypted - keep secrets server-side.
///
/// Run:
///   cargo run -p aether-examples --bin security_basics --features security
///
/// Try it:
///   curl -i -c cookies.txt http://127.0.0.1:3000/login/alice
///   curl -i -b cookies.txt http://127.0.0.1:3000/profile
///   curl -i http://127.0.0.1:3000/profile          # no cookie => 401
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Real deployments load this from configuration / a secret manager (>= 32 random bytes).
    let login_signer = CookieSigner::new(b"example-secret-change-me-32-bytes!!");
    let profile_signer = CookieSigner::new(b"example-secret-change-me-32-bytes!!");

    let config = AetherConfig::from_env()?;
    let addr = format!("{}:{}", config.host, config.port);

    let mut app = AetherApp::with_config(config);

    app = app.get("/login/{name}", move |req: RequestContext| {
        let name = req.param("name").unwrap_or("guest").to_owned();
        match login_signer.value("session", &name) {
            Ok(value) => {
                let mut r = Response::ok();
                r.headers
                    .push(("Content-Type", "text/plain; charset=utf-8".into()));
                // HttpOnly keeps it out of JS; SameSite=Lax is a sensible default.
                r.headers.push((
                    "Set-Cookie",
                    format!("session={value}; Path=/; HttpOnly; SameSite=Lax").into(),
                ));
                r.body = bytes::Bytes::from(format!("signed in as {name}\n"));
                r
            }
            Err(_) => Response::status(500, "could not sign cookie"),
        }
    });

    app = app.get("/profile", move |req: RequestContext| {
        let cookie_header = req.header("Cookie").unwrap_or("");
        let presented = cookie_header.split(';').find_map(|part| {
            let mut kv = part.trim().splitn(2, '=');
            let k = kv.next()?.trim();
            let v = kv.next()?.trim();
            (k == "session").then(|| v.to_owned())
        });

        match presented.and_then(|v| profile_signer.verify("session", &v)) {
            Some(user) => Response::json(bytes::Bytes::from(format!(
                r#"{{"user":"{user}","ok":true}}"#
            ))),
            None => Response::status(401, "missing or invalid signed cookie"),
        }
    });

    app = app.get("/", |_req| {
        Response::text("security example: /login/{name} then /profile (signed cookie)")
    });

    println!("Security (signed-cookie) example listening on http://{addr}");
    println!("  curl -i -c cookies.txt http://{addr}/login/alice");
    println!("  curl -i -b cookies.txt http://{addr}/profile");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(app.listen(&addr))
}
