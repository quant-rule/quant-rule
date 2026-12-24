use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rcgen::{
    BasicConstraints, Certificate, CertificateParams, IsCa, Issuer, KeyPair, KeyUsagePurpose,
    date_time_ymd,
};
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use super::RabbitQueue;
use crate::queue::QueueNames;

#[tokio::test]
async fn a_missing_queue_ca_fails_before_connecting() {
    let error = RabbitQueue::connect_with_tls(
        "amqps://quantrule:secret@rabbitmq:5671/%2f",
        QueueNames::new(1),
        Some(Path::new("/nonexistent/quantrule-ca.crt")),
    )
    .await
    .expect_err("a missing CA must not fall back");
    assert!(error.to_string().contains("CA bundle"), "{error}");
}

struct Ca {
    pem: String,
    params: CertificateParams,
    key: KeyPair,
}

impl Ca {
    fn new() -> Self {
        let mut params = CertificateParams::new(vec!["quantrule-queue-test-ca".to_owned()])
            .expect("CA parameters");
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        let key = KeyPair::generate().expect("CA key");
        let cert = params.self_signed(&key).expect("CA certificate");
        Self {
            pem: cert.pem(),
            params,
            key,
        }
    }

    fn leaf(&self) -> (Certificate, KeyPair) {
        let mut params =
            CertificateParams::new(vec!["127.0.0.1".to_owned()]).expect("leaf parameters");
        params.not_before = date_time_ymd(2024, 1, 1);
        params.not_after = date_time_ymd(2030, 1, 1);
        params.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
        let key = KeyPair::generate().expect("leaf key");
        let issuer = Issuer::from_params(&self.params, &self.key);
        let cert = params.signed_by(&key, &issuer).expect("signed leaf");
        (cert, key)
    }
}

fn ca_file(pem: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "qr-queue-tls-ca-{}-{}.crt",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, pem).expect("CA fixture");
    path
}

async fn serve(cert: Certificate, key: KeyPair) -> (u16, tokio::task::JoinHandle<()>) {
    let certificate = CertificateDer::from(cert.der().to_vec());
    let private_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(vec![certificate], private_key)
        .expect("server config");
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let port = listener.local_addr().expect("address").port();
    let task = tokio::spawn(async move {
        let Ok((stream, _peer)) = listener.accept().await else {
            return;
        };
        let _ = acceptor.accept(stream).await;
    });
    (port, task)
}

async fn connect(port: u16, ca: &Path) -> String {
    let url = format!("amqps://guest:guest@127.0.0.1:{port}/%2f");
    let result = tokio::time::timeout(
        Duration::from_secs(10),
        RabbitQueue::connect_with_tls(&url, QueueNames::new(1), Some(ca)),
    )
    .await
    .expect("the queue connect timed out");
    match result {
        Ok(_) => panic!("the TLS fixture is not an AMQP broker"),
        Err(error) => error.to_string(),
    }
}

#[tokio::test]
async fn the_private_ca_is_the_only_queue_root() {
    let _ = tokio_rustls::rustls::crypto::ring::default_provider().install_default();
    let trusted = Ca::new();
    let trusted_ca = ca_file(&trusted.pem);
    let (cert, key) = trusted.leaf();
    let (port, server) = serve(cert, key).await;
    let accepted = connect(port, &trusted_ca).await;
    assert!(
        !accepted.to_lowercase().contains("certificate"),
        "the private CA was rejected: {accepted}"
    );
    server.abort();
    let _ = std::fs::remove_file(trusted_ca);

    let unrelated = Ca::new();
    let unrelated_ca = ca_file(&unrelated.pem);
    let (cert, key) = trusted.leaf();
    let (port, server) = serve(cert, key).await;
    let rejected = connect(port, &unrelated_ca).await;
    assert!(
        rejected.to_lowercase().contains("certificate"),
        "an unrelated CA was not rejected as a certificate error: {rejected}"
    );
    server.abort();
    let _ = std::fs::remove_file(unrelated_ca);
}
