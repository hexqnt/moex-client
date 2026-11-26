#![cfg(all(
    any(feature = "blocking", feature = "async"),
    any(feature = "rustls-tls", feature = "native-tls")
))]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use reqwest::{Certificate, Url};

fn https_server(hostname: &str, expired: bool) -> (Url, Certificate, std::thread::JoinHandle<()>) {
    let (cert, key): (&[u8], &[u8]) = match (hostname, expired) {
        (_, true) => (
            include_bytes!("fixtures/tls/expired.der"),
            include_bytes!("fixtures/tls/expired-key.der"),
        ),
        ("localhost", false) => (
            include_bytes!("fixtures/tls/localhost.der"),
            include_bytes!("fixtures/tls/localhost-key.der"),
        ),
        _ => (
            include_bytes!("fixtures/tls/wrong-host.der"),
            include_bytes!("fixtures/tls/wrong-host-key.der"),
        ),
    };
    let config = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(
        vec![cert.to_vec().into()],
        rustls::pki_types::PrivatePkcs8KeyDer::from(key.to_vec()).into(),
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!(
        "https://localhost:{}/iss/",
        listener.local_addr().unwrap().port()
    ))
    .unwrap();
    let thread = std::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        socket
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let connection = rustls::ServerConnection::new(Arc::new(config)).unwrap();
        let mut stream = rustls::StreamOwned::new(connection, socket);
        let mut request = [0; 4096];
        // Отказ клиента при проверке сертификата — ожидаемый исход отрицательных тестов.
        if stream.read(&mut request).is_ok_and(|len| len > 0) {
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}");
            let _ = stream.flush();
        }
    });
    (
        url,
        Certificate::from_der(include_bytes!("fixtures/tls/ca.der")).unwrap(),
        thread,
    )
}

macro_rules! send {
    (blocking, $client:expr) => {
        $client.raw().path("engines").send_payload()
    };
    (asynchronous, $client:expr) => {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on($client.raw().path("engines").send_payload())
    };
}

macro_rules! tls_tests {
    ($module:ident, $client:ty, $http:ty, $mode:ident) => {
        mod $module {
            use super::*;

            #[test]
            fn additional_ca_is_trusted_and_repeated_calls_accumulate() {
                let (url, ca, server) = https_server("localhost", false);
                let unrelated_ca =
                    Certificate::from_der(include_bytes!("fixtures/tls/wrong-host.der")).unwrap();
                let client = <$client>::builder()
                    .base_url(url)
                    .no_proxy()
                    .timeout(Duration::from_secs(5))
                    .tls_certs_merge([ca])
                    .tls_certs_merge([unrelated_ca])
                    .tls_certs_merge([])
                    .build()
                    .unwrap();
                assert_eq!(send!($mode, client).unwrap(), "{}");
                server.join().unwrap();
            }

            #[test]
            fn supplied_client_ignores_builder_ca_in_either_call_order() {
                for client_first in [true, false] {
                    let (url, ca, server) = https_server("localhost", false);
                    let http = <$http>::builder()
                        .no_proxy()
                        .timeout(Duration::from_secs(5))
                        .build()
                        .unwrap();
                    let builder = <$client>::builder().base_url(url);
                    let client = if client_first {
                        builder.client(http).tls_certs_merge([ca])
                    } else {
                        builder.tls_certs_merge([ca]).client(http)
                    }
                    .build()
                    .unwrap();
                    assert!(send!($mode, client).is_err());
                    server.join().unwrap();
                }
            }

            #[test]
            fn unknown_ca_is_rejected() {
                let (url, _, server) = https_server("localhost", false);
                let client = <$client>::builder()
                    .base_url(url)
                    .no_proxy()
                    .timeout(Duration::from_secs(5))
                    .build()
                    .unwrap();
                assert!(send!($mode, client).is_err());
                server.join().unwrap();
            }

            #[test]
            fn additional_ca_preserves_hostname_and_expiration_checks() {
                for (hostname, expired) in [("other.test", false), ("localhost", true)] {
                    let (url, ca, server) = https_server(hostname, expired);
                    let client = <$client>::builder()
                        .base_url(url)
                        .no_proxy()
                        .timeout(Duration::from_secs(5))
                        .tls_certs_merge([ca])
                        .build()
                        .unwrap();
                    assert!(send!($mode, client).is_err());
                    server.join().unwrap();
                }
            }
        }
    };
}

#[cfg(feature = "blocking")]
tls_tests!(
    blocking,
    moex_client::blocking::Client,
    reqwest::blocking::Client,
    blocking
);
#[cfg(feature = "async")]
tls_tests!(
    asynchronous,
    moex_client::r#async::Client,
    reqwest::Client,
    asynchronous
);
