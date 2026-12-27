use aether::prelude::*;

/// HTTPS over TLS (optional feature: `tls`).
///
/// This example mints a self-signed certificate in memory at startup (no files, no
/// secrets committed) and serves HTTPS on one port. The same listener can also answer
/// plaintext HTTP/1.1 unless you call `.require_tls(true)`.
///
/// Run:
///   cargo run -p aether-examples --bin tls_https --features tls
///
/// Try it (trust the throwaway cert):
///   curl -k https://127.0.0.1:3000/
///   curl -k https://127.0.0.1:3000/health
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (chain_pem, key_pem) = self_signed_localhost();

    let config = AetherConfig::from_env()?;
    let addr = format!("{}:{}", config.host, config.port);

    let app = AetherApp::with_config(config)
        .get("/", |_req| Response::text("hello over HTTPS (TLS)"))
        .get("/health", |_req| {
            Response::json(bytes::Bytes::from_static(br#"{"ok":true,"tls":true}"#))
        })
        // TLS is opt-in: provide cert + key (PEM). ALPN advertises h2 and http/1.1.
        .tls_from_pem(&chain_pem, &key_pem)?
        // Comment this out if you want the same port to also answer plaintext HTTP.
        .require_tls(true);

    println!("HTTPS listening on https://{addr} (self-signed cert, dev only)");
    println!("  curl -k https://{addr}/");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(app.listen(&addr))
}

/// Mints a throwaway CA + localhost leaf certificate. For development only.
fn self_signed_localhost() -> (Vec<u8>, Vec<u8>) {
    use rcgen::{
        BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer,
        KeyPair, KeyUsagePurpose,
    };

    let mut ca_params = CertificateParams::new(Vec::<String>::new()).expect("ca params");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "Aether example CA");
    ca_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
    ];
    let ca_key = KeyPair::generate().expect("ca key");
    let ca_cert = ca_params.self_signed(&ca_key).expect("self-signed ca");
    let issuer = Issuer::new(ca_params, ca_key);

    let mut leaf_params =
        CertificateParams::new(vec!["localhost".to_string()]).expect("leaf params");
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, "localhost");
    leaf_params.use_authority_key_identifier_extension = true;
    leaf_params
        .key_usages
        .push(KeyUsagePurpose::DigitalSignature);
    leaf_params
        .extended_key_usages
        .push(ExtendedKeyUsagePurpose::ServerAuth);
    let leaf_key = KeyPair::generate().expect("leaf key");
    let leaf = leaf_params
        .signed_by(&leaf_key, &issuer)
        .expect("signed leaf");

    let mut chain = leaf.pem().into_bytes();
    chain.extend_from_slice(ca_cert.pem().as_bytes());
    (chain, leaf_key.serialize_pem().into_bytes())
}
