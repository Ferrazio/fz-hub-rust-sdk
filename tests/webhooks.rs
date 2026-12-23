//! Assinatura, chaves e leitura de webhooks.
#![cfg(feature = "webhooks")]

#[allow(dead_code)]
mod harness;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use ed25519_dalek::{Signer, SigningKey};
use ferrazio::webhooks::{WebhookEvent, WebhookFailure, WebhookHeaders, WebhookVerifier};
use ferrazio::{ApiErrorKind, Error, Result};
use harness::{Reply, Server};
use serde_json::{Value, json};

const NOW: u64 = 1_800_000_000;
const BODY: &[u8] = br#"{"type":"pay.pix.received","event_id":"77","data":{"a":1}}"#;

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

fn key_set(keys: &[(&str, &SigningKey)]) -> Reply {
    let keys: Vec<Value> = keys
        .iter()
        .map(|(kid, key)| json!({"kid": kid, "kty": "OKP", "x": URL_SAFE_NO_PAD.encode(key.verifying_key().as_bytes())}))
        .collect();
    Reply::json(200, json!({ "keys": keys }))
}

fn signed(body: &[u8], kid: &str, key: &SigningKey, at: u64) -> Vec<(String, String)> {
    let mut message = format!("v1:{at}:").into_bytes();
    message.extend_from_slice(body);
    let signature = STANDARD.encode(key.sign(&message).to_bytes());
    [
        ("X-Ferrazio-Key-Id", kid.to_owned()),
        ("X-Ferrazio-Signature", signature),
        ("X-Ferrazio-Timestamp", at.to_string()),
    ]
    .map(|(name, value)| (name.to_owned(), value))
    .to_vec()
}

struct Setup {
    server: Server,
    verifier: WebhookVerifier,
    now: Arc<AtomicU64>,
}

async fn setup(replies: impl IntoIterator<Item = Reply>) -> Setup {
    let server = Server::replies(replies).await;
    let now = Arc::new(AtomicU64::new(NOW));
    let clock = now.clone();
    let verifier = server
        .client()
        .webhooks()
        .verifier()
        .clock(move || UNIX_EPOCH + Duration::from_secs(clock.load(Ordering::SeqCst)));
    Setup {
        server,
        verifier,
        now,
    }
}

impl Setup {
    async fn verify(&self, body: &[u8], headers: Vec<(String, String)>) -> Result<WebhookEvent> {
        self.verifier
            .verify(body, headers.into_iter().collect::<WebhookHeaders>())
            .await
    }
}

fn reason(result: Result<WebhookEvent>) -> WebhookFailure {
    match result {
        Err(Error::Webhook(error)) => error.reason,
        other => panic!("esperava recusa, veio {other:?}"),
    }
}

#[tokio::test]
async fn aceita_o_valido_e_guarda_as_chaves() {
    let t = setup([key_set(&[("k1", &key(1))])]).await;
    let mut headers = signed(BODY, "k1", &key(1), NOW - 10);
    headers.push(("x-ferrazio-event".into(), "pay.pix.received".into()));
    headers.push(("x-ferrazio-delivery".into(), "d1".into()));
    let event = t.verify(BODY, headers.clone()).await.unwrap();
    assert_eq!(event.event_type.as_deref(), Some("pay.pix.received"));
    assert_eq!(event.event_id.as_deref(), Some("77"));
    assert_eq!(event.delivery_id.as_deref(), Some("d1"));
    assert_eq!((event.timestamp, event.key_id.as_str()), (NOW - 10, "k1"));
    assert_eq!(event.payload["data"]["a"], 1);
    t.verify(BODY, headers).await.unwrap();
    let received = t.server.received();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].path, "/v1/hooks/signing-keys");
    assert!(received[0].header("authorization").is_some());
}

#[tokio::test]
async fn recusa_adulterado_antigo_futuro_e_incompleto() {
    let t = setup([key_set(&[("k1", &key(1))])]).await;
    let headers = signed(BODY, "k1", &key(1), NOW);
    assert_eq!(
        reason(t.verify(b"{}", headers.clone()).await),
        WebhookFailure::InvalidSignature
    );
    for at in [NOW - 301, NOW + 301] {
        let headers = signed(BODY, "k1", &key(1), at);
        assert_eq!(
            reason(t.verify(BODY, headers).await),
            WebhookFailure::TimestampOutOfTolerance
        );
    }
    for missing in 0..3 {
        let mut headers = headers.clone();
        headers.remove(missing);
        assert_eq!(
            reason(t.verify(BODY, headers).await),
            WebhookFailure::MissingHeaders
        );
    }
    let mut garbage = headers;
    garbage[1].1 = "não é base64".into();
    assert_eq!(
        reason(t.verify(BODY, garbage).await),
        WebhookFailure::InvalidSignature
    );
}

#[tokio::test]
async fn cabecalho_que_contradiz_o_corpo_e_recusado() {
    let t = setup([key_set(&[("k1", &key(1))])]).await;
    for (name, value) in [
        ("X-Ferrazio-Event", "pay.outro"),
        ("X-Ferrazio-Event-Id", "78"),
    ] {
        let mut headers = signed(BODY, "k1", &key(1), NOW);
        headers.push((name.into(), value.into()));
        assert_eq!(
            reason(t.verify(BODY, headers).await),
            WebhookFailure::InvalidPayload
        );
    }
}

#[tokio::test]
async fn le_corpo_legado_personalizado_vazio_e_id_de_64_bits() {
    let t = setup([key_set(&[("k1", &key(1))])]).await;
    let cases: [(&[u8], Option<&str>, Option<&str>); 4] = [
        (br#"{"event_type":"a.b"}"#, Some("a.b"), None),
        (br#"{"qualquer":1}"#, None, None),
        (b"", None, None),
        (
            br#"{"type":"a","event_id":9007199254740993}"#,
            Some("a"),
            Some("9007199254740993"),
        ),
    ];
    for (body, event_type, event_id) in cases {
        let event = t
            .verify(body, signed(body, "k1", &key(1), NOW))
            .await
            .unwrap();
        assert_eq!(event.event_type.as_deref(), event_type);
        assert_eq!(event.event_id.as_deref(), event_id);
    }
    let broken = b"{";
    let headers = signed(broken, "k1", &key(1), NOW);
    assert_eq!(
        reason(t.verify(broken, headers).await),
        WebhookFailure::InvalidPayload
    );
}

#[tokio::test]
async fn acompanha_a_troca_de_chave_com_no_maximo_uma_busca_por_minuto() {
    let t = setup([key_set(&[("k1", &key(1))]), key_set(&[("k2", &key(2))])]).await;
    t.verify(BODY, signed(BODY, "k1", &key(1), NOW))
        .await
        .unwrap();
    // Chave nova logo depois da busca: o intervalo ainda não passou.
    let headers = signed(BODY, "k2", &key(2), NOW);
    assert_eq!(
        reason(t.verify(BODY, headers.clone()).await),
        WebhookFailure::UnknownKey
    );
    assert_eq!(t.server.received().len(), 1);
    t.now.store(NOW + 60, Ordering::SeqCst);
    t.verify(BODY, headers).await.unwrap();
    assert_eq!(t.server.received().len(), 2);
    for _ in 0..3 {
        let headers = signed(BODY, "k9", &key(9), NOW);
        assert_eq!(
            reason(t.verify(BODY, headers).await),
            WebhookFailure::UnknownKey
        );
    }
    assert_eq!(t.server.received().len(), 2);
}

#[tokio::test]
async fn conjunto_vazio_de_chaves_respeita_o_intervalo() {
    let t = setup([key_set(&[])]).await;
    for _ in 0..3 {
        let headers = signed(BODY, "k1", &key(1), NOW);
        assert_eq!(
            reason(t.verify(BODY, headers).await),
            WebhookFailure::UnknownKey
        );
    }
    assert_eq!(t.server.received().len(), 1);
}

#[tokio::test]
async fn falha_ao_buscar_chave_nao_e_recusa() {
    let t = setup([Reply::new(500, ""), key_set(&[("k1", &key(1))])]).await;
    let headers = signed(BODY, "k1", &key(1), NOW);
    let error = t.verify(BODY, headers.clone()).await.unwrap_err();
    assert_eq!(error.kind(), Some(ApiErrorKind::Server));
    t.verify(BODY, headers).await.unwrap();
}

#[tokio::test]
async fn verificador_de_aplicativo_usa_a_rota_de_oauth() {
    let server = Server::replies([key_set(&[("k1", &key(1))])]).await;
    let verifier = server
        .client()
        .oauth_app()
        .verifier()
        .clock(|| UNIX_EPOCH + Duration::from_secs(NOW));
    let headers: WebhookHeaders = signed(BODY, "k1", &key(1), NOW).into_iter().collect();
    verifier.verify(BODY, headers).await.unwrap();
    assert_eq!(server.received()[0].path, "/v1/oauth/signing-keys");
}
