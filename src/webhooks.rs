//! Verificação dos webhooks da plataforma.
//!
//! Só o corpo é assinado (`v1:{X-Ferrazio-Timestamp}:{corpo}`, Ed25519). Por isso
//! o tipo e o id do evento saem do corpo, nunca dos cabeçalhos.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::alphabet::{STANDARD, URL_SAFE};
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use ed25519_dalek::{Signature, VerifyingKey};
use reqwest::Method;
use reqwest::header::HeaderMap;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::sync::Mutex;

use crate::call::Call;
use crate::client::{BoxFuture, Ferrazio};
use crate::error::{Error, Result, text_of};

const ANY_PADDING: GeneralPurposeConfig =
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent);
const BASE64: GeneralPurpose = GeneralPurpose::new(&STANDARD, ANY_PADDING);
const BASE64_URL: GeneralPurpose = GeneralPurpose::new(&URL_SAFE, ANY_PADDING);

/// Chave pública Ed25519 com que a plataforma assina.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct WebhookKey {
    /// Id da chave, o mesmo do cabeçalho `X-Ferrazio-Key-Id`.
    pub kid: String,
    /// Chave pública em base64url, 32 bytes.
    pub x: String,
}

impl WebhookKey {
    /// Chave que você guardou por conta própria.
    pub fn new(kid: impl Into<String>, x: impl Into<String>) -> Self {
        WebhookKey {
            kid: kid.into(),
            x: x.into(),
        }
    }
}

/// Por que um webhook foi recusado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WebhookFailure {
    /// Falta cabeçalho de assinatura.
    MissingHeaders,
    /// Assinado há tempo demais, ou no futuro.
    TimestampOutOfTolerance,
    /// Nenhuma chave conhecida tem o id informado.
    UnknownKey,
    /// A assinatura não confere.
    InvalidSignature,
    /// O corpo não é JSON, ou um cabeçalho contradiz o corpo assinado.
    InvalidPayload,
}

/// O webhook não é confiável. Responda 400 e não processe.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WebhookVerificationError {
    /// Motivo da recusa.
    pub reason: WebhookFailure,
}

impl fmt::Display for WebhookVerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.reason {
            WebhookFailure::MissingHeaders => {
                "webhook recusado: falta X-Ferrazio-Key-Id, X-Ferrazio-Signature ou \
                 X-Ferrazio-Timestamp"
            }
            WebhookFailure::TimestampOutOfTolerance => {
                "webhook recusado: horário fora da tolerância"
            }
            WebhookFailure::UnknownKey => "webhook recusado: chave de assinatura desconhecida",
            WebhookFailure::InvalidSignature => "webhook recusado: a assinatura não confere",
            WebhookFailure::InvalidPayload => {
                "webhook recusado: o corpo não é JSON ou contradiz os cabeçalhos"
            }
        })
    }
}

impl std::error::Error for WebhookVerificationError {}

impl From<WebhookFailure> for Error {
    fn from(reason: WebhookFailure) -> Self {
        Error::Webhook(WebhookVerificationError { reason })
    }
}

/// Cabeçalhos de um webhook recebido.
///
/// Vem de um `HeaderMap` (axum, hyper, reqwest, actix com `http` 1) ou de pares
/// de texto.
#[derive(Debug, Clone, Default)]
pub struct WebhookHeaders {
    key_id: Option<String>,
    signature: Option<String>,
    timestamp: Option<String>,
    event: Option<String>,
    event_id: Option<String>,
    delivery: Option<String>,
}

impl<N: AsRef<str>, V: Into<String>> FromIterator<(N, V)> for WebhookHeaders {
    fn from_iter<I: IntoIterator<Item = (N, V)>>(pairs: I) -> Self {
        let mut headers = WebhookHeaders::default();
        for (name, value) in pairs {
            let slot = match name.as_ref().to_ascii_lowercase().as_str() {
                "x-ferrazio-key-id" => &mut headers.key_id,
                "x-ferrazio-signature" => &mut headers.signature,
                "x-ferrazio-timestamp" => &mut headers.timestamp,
                "x-ferrazio-event" => &mut headers.event,
                "x-ferrazio-event-id" => &mut headers.event_id,
                "x-ferrazio-delivery" => &mut headers.delivery,
                _ => continue,
            };
            slot.get_or_insert(value.into());
        }
        headers
    }
}

impl From<&HeaderMap> for WebhookHeaders {
    fn from(headers: &HeaderMap) -> Self {
        headers
            .iter()
            .filter_map(|(name, value)| Some((name.as_str(), value.to_str().ok()?)))
            .collect()
    }
}

/// Webhook com assinatura e horário conferidos.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WebhookEvent {
    /// Tipo do evento, como `pay.pix.received`. `None` quando o corpo não traz.
    pub event_type: Option<String>,
    /// Id do evento, para descartar repetição. `None` quando o corpo não traz.
    pub event_id: Option<String>,
    /// Id desta entrega. Não é assinado: use só para descartar repetição, junto do `event_id`.
    pub delivery_id: Option<String>,
    /// Horário da assinatura, em segundos Unix.
    pub timestamp: u64,
    /// Chave que assinou.
    pub key_id: String,
    /// Corpo em JSON. `Null` quando a entrega veio sem corpo.
    pub payload: Value,
}

impl WebhookEvent {
    /// Lê o corpo num tipo seu.
    pub fn payload_as<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        T::deserialize(&self.payload)
    }
}

/// Confere um webhook com chaves que você já tem. `now` em segundos Unix.
///
/// Prefira [`WebhookVerifier`], que busca as chaves e acompanha a troca delas.
pub fn verify_signature(
    raw_body: &[u8],
    headers: &WebhookHeaders,
    keys: &[WebhookKey],
    tolerance: Duration,
    now: u64,
) -> Result<(), WebhookVerificationError> {
    let refuse = |reason| Err(WebhookVerificationError { reason });
    let (Some(key_id), Some(signature), Some(timestamp)) = (
        filled(&headers.key_id),
        filled(&headers.signature),
        filled(&headers.timestamp),
    ) else {
        return refuse(WebhookFailure::MissingHeaders);
    };
    let recent = timestamp.bytes().all(|byte| byte.is_ascii_digit())
        && timestamp
            .parse::<u64>()
            .is_ok_and(|signed| now.abs_diff(signed) <= tolerance.as_secs());
    if !recent {
        return refuse(WebhookFailure::TimestampOutOfTolerance);
    }
    let Some(key) = keys.iter().find(|key| key.kid == key_id) else {
        return refuse(WebhookFailure::UnknownKey);
    };
    let mut message = format!("v1:{timestamp}:").into_bytes();
    message.extend_from_slice(raw_body);
    let valid = || {
        let key: [u8; 32] = BASE64_URL.decode(&key.x).ok()?.try_into().ok()?;
        let signature: [u8; 64] = BASE64.decode(signature).ok()?.try_into().ok()?;
        VerifyingKey::from_bytes(&key)
            .ok()?
            .verify_strict(&message, &Signature::from_bytes(&signature))
            .ok()
    };
    match valid() {
        Some(()) => Ok(()),
        None => refuse(WebhookFailure::InvalidSignature),
    }
}

fn filled(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|text| !text.is_empty())
}

/// De onde vêm as chaves de um [`WebhookVerifier`].
pub trait KeySource: Send + Sync {
    /// Conjunto atual de chaves.
    fn keys(&self) -> BoxFuture<'_, Result<Vec<WebhookKey>>>;
}

pub(crate) struct ApiKeys {
    pub(crate) client: Ferrazio,
    pub(crate) route: &'static str,
}

impl KeySource for ApiKeys {
    fn keys(&self) -> BoxFuture<'_, Result<Vec<WebhookKey>>> {
        #[derive(Deserialize)]
        struct KeySet {
            #[serde(default)]
            keys: Vec<Value>,
        }
        Box::pin(async {
            let set: KeySet = Call::json(&self.client, Method::GET, self.route, &[])
                .send()
                .await?;
            // Chave de outro tipo não atrapalha as que servem.
            Ok(set
                .keys
                .into_iter()
                .filter_map(|key| serde_json::from_value(key).ok())
                .collect())
        })
    }
}

/// Webhooks da plataforma. Venha por [`Ferrazio::webhooks`].
#[derive(Debug, Clone)]
pub struct Webhooks(Ferrazio);

impl Webhooks {
    pub(crate) fn new(client: Ferrazio) -> Self {
        Webhooks(client)
    }

    /// Chaves públicas atuais (`GET /v1/hooks/signing-keys`).
    pub async fn keys(&self) -> Result<Vec<WebhookKey>> {
        self.source().keys().await
    }

    /// Verificador com chaves em cache. Crie um só e reaproveite.
    pub fn verifier(&self) -> WebhookVerifier {
        WebhookVerifier::new(self.source())
    }

    fn source(&self) -> ApiKeys {
        ApiKeys {
            client: self.0.clone(),
            route: "/v1/hooks/signing-keys",
        }
    }
}

type Clock = Arc<dyn Fn() -> SystemTime + Send + Sync>;

#[derive(Default)]
struct Cache {
    keys: Arc<[WebhookKey]>,
    fetched_at: Option<SystemTime>,
}

/// Confere webhooks com chaves em cache, acompanhando a troca delas.
///
/// Chave desconhecida ou assinatura que não confere provoca uma nova busca (no
/// máximo uma por minuto) antes da recusa.
pub struct WebhookVerifier {
    source: Box<dyn KeySource>,
    cache: Mutex<Cache>,
    tolerance: Duration,
    refetch_interval: Duration,
    max_key_age: Option<Duration>,
    clock: Clock,
}

impl fmt::Debug for WebhookVerifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebhookVerifier")
            .field("tolerance", &self.tolerance)
            .finish_non_exhaustive()
    }
}

impl WebhookVerifier {
    /// Verificador com as chaves vindas de `source`.
    pub fn new(source: impl KeySource + 'static) -> Self {
        WebhookVerifier {
            source: Box::new(source),
            cache: Mutex::default(),
            tolerance: Duration::from_secs(300),
            refetch_interval: Duration::from_secs(60),
            max_key_age: None,
            clock: Arc::new(SystemTime::now),
        }
    }

    /// Maior distância aceita entre agora e a assinatura. Padrão: 5 minutos.
    #[must_use]
    pub fn tolerance(mut self, tolerance: Duration) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// Menor intervalo entre duas buscas de chave. Padrão: 1 minuto.
    #[must_use]
    pub fn refetch_interval(mut self, interval: Duration) -> Self {
        self.refetch_interval = interval;
        self
    }

    /// Idade a partir da qual as chaves são buscadas de novo. Desligado por padrão.
    #[must_use]
    pub fn max_key_age(mut self, age: Duration) -> Self {
        self.max_key_age = Some(age);
        self
    }

    /// Relógio próprio, para testes.
    #[must_use]
    pub fn clock(mut self, clock: impl Fn() -> SystemTime + Send + Sync + 'static) -> Self {
        self.clock = Arc::new(clock);
        self
    }

    /// Confere assinatura e horário e lê o corpo.
    ///
    /// `raw_body` é o corpo exatamente como chegou, nunca um JSON remontado.
    /// Recusa sai como [`Error::Webhook`]; falha ao buscar as chaves sai como os
    /// demais erros (nesse caso responda 5xx, para a entrega ser repetida).
    pub async fn verify(
        &self,
        raw_body: &[u8],
        headers: impl Into<WebhookHeaders>,
    ) -> Result<WebhookEvent> {
        let headers = headers.into();
        let now = (self.clock)();
        let seconds = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let check = |keys: &[WebhookKey]| {
            verify_signature(raw_body, &headers, keys, self.tolerance, seconds)
        };
        let (keys, fetched_at) = self.current_keys(now).await?;
        if let Err(refusal) = check(&keys) {
            let stale = matches!(
                refusal.reason,
                WebhookFailure::UnknownKey | WebhookFailure::InvalidSignature
            );
            match if stale {
                self.newer_keys(now, fetched_at).await?
            } else {
                None
            } {
                Some(keys) => check(&keys).map_err(Error::Webhook)?,
                None => return Err(Error::Webhook(refusal)),
            }
        }

        let payload = if raw_body.trim_ascii().is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(raw_body)
                .map_err(|_| Error::from(WebhookFailure::InvalidPayload))?
        };
        let field = |name: &str| payload.get(name).and_then(text_of);
        let event_type = field("type").or_else(|| field("event_type"));
        let event_id = field("event_id");
        for (header, signed) in [
            (&headers.event, &event_type),
            (&headers.event_id, &event_id),
        ] {
            if let (Some(header), Some(signed)) = (header, signed)
                && header != signed
            {
                return Err(WebhookFailure::InvalidPayload.into());
            }
        }
        Ok(WebhookEvent {
            event_type,
            event_id,
            delivery_id: headers.delivery,
            timestamp: headers
                .timestamp
                .and_then(|text| text.parse().ok())
                .unwrap_or_default(),
            key_id: headers.key_id.unwrap_or_default(),
            payload,
        })
    }

    /// Chaves do cache; busca na primeira vez e quando passam da idade máxima.
    async fn current_keys(
        &self,
        now: SystemTime,
    ) -> Result<(Arc<[WebhookKey]>, Option<SystemTime>)> {
        let mut cache = self.cache.lock().await;
        let expired = match (cache.fetched_at, self.max_key_age) {
            (None, _) => true,
            (Some(at), Some(age)) => now.duration_since(at).unwrap_or_default() >= age,
            (Some(_), None) => false,
        };
        if expired {
            self.fetch(&mut cache, now).await?;
        }
        Ok((cache.keys.clone(), cache.fetched_at))
    }

    /// Chaves mais novas que as de `used`, ou `None` se o intervalo mínimo ainda não passou.
    async fn newer_keys(
        &self,
        now: SystemTime,
        used: Option<SystemTime>,
    ) -> Result<Option<Arc<[WebhookKey]>>> {
        let mut cache = self.cache.lock().await;
        // Outra entrega já buscou enquanto esta esperava.
        if cache.fetched_at != used {
            return Ok(Some(cache.keys.clone()));
        }
        let recent = cache
            .fetched_at
            .is_some_and(|at| now.duration_since(at).unwrap_or_default() < self.refetch_interval);
        if recent {
            return Ok(None);
        }
        self.fetch(&mut cache, now).await?;
        Ok(Some(cache.keys.clone()))
    }

    async fn fetch(&self, cache: &mut Cache, now: SystemTime) -> Result<()> {
        cache.keys = self.source.keys().await?.into();
        cache.fetched_at = Some(now);
        Ok(())
    }
}
