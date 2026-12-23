//! Erros devolvidos pelo SDK.

use std::error::Error as StdError;
use std::fmt;
use std::time::Duration;

use reqwest::header::HeaderMap;
use serde_json::Value;

/// Resultado de toda chamada do SDK.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Causa genérica, para erros que vêm do seu código (provedor de token, relógio etc.).
pub type BoxError = Box<dyn StdError + Send + Sync>;

/// Tudo o que pode dar errado numa chamada.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// O cliente foi configurado de forma inválida (endereço, cabeçalho etc.).
    Config(String),
    /// A chamada foi recusada antes de sair: parâmetro de rota vazio, corpo que não vira JSON etc.
    InvalidRequest(String),
    /// Não foi possível falar com a API, ou a conexão caiu durante a resposta.
    Connection {
        /// O que aconteceu, sem o endereço completo nem credenciais.
        message: String,
        /// Erro original da biblioteca HTTP.
        source: reqwest::Error,
    },
    /// A tentativa passou do prazo configurado.
    Timeout(Duration),
    /// A API respondeu com um status de erro.
    Api(Box<ApiError>),
    /// A resposta de sucesso não tem o formato esperado.
    Decode {
        /// Método e modelo da rota.
        route: String,
        /// Status da resposta.
        status: u16,
        /// O que não bateu, sem o conteúdo da resposta.
        message: String,
    },
    /// O seu [`AccessTokenProvider`](crate::AccessTokenProvider) falhou.
    AccessToken(BoxError),
    /// O webhook não é confiável. Responda 400 e não processe.
    #[cfg(feature = "webhooks")]
    Webhook(crate::webhooks::WebhookVerificationError),
}

impl Error {
    /// O erro da API, quando a API chegou a responder.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(error) => Some(error),
            _ => None,
        }
    }

    /// Classe do erro da API, para usar em `match`.
    pub fn kind(&self) -> Option<ApiErrorKind> {
        self.api().map(|error| error.kind)
    }

    /// Status HTTP, quando a API respondeu com erro.
    pub fn status(&self) -> Option<u16> {
        self.api().map(|error| error.status)
    }

    /// O recurso não existe, ou a API não identificou quem chama
    /// (veja [`ApiError::unidentified`]).
    pub fn is_not_found(&self) -> bool {
        self.kind() == Some(ApiErrorKind::NotFound)
    }

    /// A chamada passou do prazo.
    pub fn is_timeout(&self) -> bool {
        matches!(self, Error::Timeout(_))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Config(message) | Error::InvalidRequest(message) => f.write_str(message),
            Error::Connection { message, .. } => f.write_str(message),
            Error::Timeout(limit) => {
                write!(f, "a chamada passou do prazo de {} ms", limit.as_millis())
            }
            Error::Api(error) => error.fmt(f),
            Error::Decode {
                route,
                status,
                message,
            } => write!(f, "resposta {status} inesperada de {route}: {message}"),
            Error::AccessToken(error) => write!(f, "falha ao obter o token de acesso: {error}"),
            #[cfg(feature = "webhooks")]
            Error::Webhook(error) => error.fmt(f),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Connection { source, .. } => Some(source),
            Error::AccessToken(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

/// Classe de um erro da API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApiErrorKind {
    /// 400: requisição malformada.
    BadRequest,
    /// 401: credencial ausente, inválida ou expirada.
    Authentication,
    /// `401 token_expired`: o token OAuth expirou; renove e repita.
    TokenExpired,
    /// `401 app_installation_revoked`: o dono desconectou o aplicativo. Renovar
    /// não resolve; a loja precisa ser conectada de novo.
    AppInstallationRevoked,
    /// 402: a organização não contratou o módulo desta rota.
    ModuleNotEntitled,
    /// 403: falta permissão ao membro ou à chave de API.
    PermissionDenied,
    /// `403 human_required`: a ação precisa de uma pessoa; token de aplicativo não serve.
    HumanRequired,
    /// 404: o recurso não existe, ou quem chama não foi identificado.
    NotFound,
    /// 409: conflito com o estado atual do recurso.
    Conflict,
    /// 412: uma pré-condição da operação não foi atendida.
    PreconditionFailed,
    /// 422: a validação dos campos falhou. Veja [`ApiError::details`].
    Validation,
    /// 428: a operação exige sessão com segundo fator.
    StepUpRequired,
    /// 429: limite de chamadas atingido. Veja [`ApiError::retry_after`].
    RateLimit,
    /// 5xx: falha da plataforma. Veja [`ApiError::incident_id`].
    Server,
    /// Qualquer outro status.
    Other,
}

/// Um campo recusado na validação (422).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldError {
    /// Nome do campo.
    pub field: String,
    /// Motivo da recusa.
    pub message: String,
}

/// A API respondeu com um status de erro.
///
/// Decida por [`kind`](Self::kind) ou por [`code`](Self::code), nunca pelo texto
/// da mensagem, que pode mudar.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ApiError {
    /// Status HTTP.
    pub status: u16,
    /// Classe do erro.
    pub kind: ApiErrorKind,
    /// Nome estável da classe, como `validation` ou `not_found`.
    pub error: String,
    /// Motivo específico da rota; igual a `error` quando a API não informa outro.
    pub code: String,
    /// A frase da própria API, quando ela mandou uma.
    pub message: Option<String>,
    /// Id da requisição. Informe-o ao suporte.
    pub request_id: Option<String>,
    /// Id que acompanha a requisição entre serviços.
    pub correlation_id: Option<String>,
    /// Id do incidente, só em erro interno.
    pub incident_id: Option<String>,
    /// Campos recusados (422).
    pub details: Vec<FieldError>,
    /// Quanto a API pediu para esperar (`Retry-After`).
    pub retry_after: Option<Duration>,
    /// Método HTTP da chamada.
    pub method: String,
    /// Caminho da chamada, sem a query.
    pub path: String,
    /// Cabeçalhos da resposta.
    pub headers: HeaderMap,
    /// Corpo da resposta: o JSON, ou um texto quando não é JSON. `None` se veio vazio.
    pub body: Option<Value>,
}

impl ApiError {
    pub(crate) fn new(
        status: u16,
        method: &str,
        path: &str,
        headers: HeaderMap,
        body: &[u8],
    ) -> Self {
        let body = if body.is_empty() {
            None
        } else {
            Some(
                serde_json::from_slice(body)
                    .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(body).into_owned())),
            )
        };
        let object = body.as_ref().and_then(Value::as_object);
        let text = |name: &str| object.and_then(|fields| fields.get(name)).and_then(text_of);
        // Forma curta: `{ "error": "<frase>" }`, sem `message` nem `code`.
        let thin = object
            .is_some_and(|fields| !fields.contains_key("message") && !fields.contains_key("code"));
        let error = match text("error") {
            Some(slug) if !thin => slug,
            _ => default_slug(status).to_owned(),
        };
        let message = text("message").or_else(|| if thin { text("error") } else { None });
        let code = text("code").unwrap_or_else(|| error.clone());
        let details = object
            .and_then(|fields| fields.get("details"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| FieldError {
                        field: item.get("field").and_then(text_of).unwrap_or_default(),
                        message: item.get("message").and_then(text_of).unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let header = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        };
        ApiError {
            status,
            kind: kind_of(status, &code),
            request_id: text("request_id").or_else(|| header("x-request-id")),
            correlation_id: text("correlation_id"),
            incident_id: text("incident_id"),
            retry_after: parse_retry_after(&headers),
            error,
            code,
            message,
            details,
            method: method.to_owned(),
            path: path.to_owned(),
            headers,
            body,
        }
    }

    /// A API não identificou quem chama: sessão expirada, chave inválida ou
    /// organização fora do escopo respondem 404 com o motivo `unidentified` (ou
    /// corpo vazio). Numa rota do SDK, é o sinal para entrar de novo.
    pub fn unidentified(&self) -> bool {
        self.status == 404 && (self.body.is_none() || self.code == "unidentified")
    }

    /// O status veio da rede no caminho (520 a 530), sem chegar à API.
    pub fn edge(&self) -> bool {
        is_edge_status(self.status)
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} falhou com {}",
            self.method, self.path, self.status
        )?;
        if let Some(message) = &self.message {
            write!(f, ": {message}")?;
        } else if self.unidentified() {
            f.write_str(
                ": não encontrado (a API responde assim a rota desconhecida e a credencial \
                 ausente, inválida ou fora do escopo)",
            )?;
        }
        if self.code != self.error {
            write!(f, " [{}]", self.code)?;
        }
        if let Some(id) = &self.request_id {
            write!(f, " (request_id {id})")?;
        }
        Ok(())
    }
}

impl StdError for ApiError {}

/// Texto não vazio, ou os dígitos de um número inteiro.
pub(crate) fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) if number.is_i64() || number.is_u64() => Some(number.to_string()),
        _ => None,
    }
}

pub(crate) fn is_edge_status(status: u16) -> bool {
    (520..=530).contains(&status)
}

fn kind_of(status: u16, code: &str) -> ApiErrorKind {
    match status {
        400 => ApiErrorKind::BadRequest,
        401 if code == "token_expired" => ApiErrorKind::TokenExpired,
        401 if code == "app_installation_revoked" => ApiErrorKind::AppInstallationRevoked,
        401 => ApiErrorKind::Authentication,
        402 => ApiErrorKind::ModuleNotEntitled,
        403 if code == "human_required" => ApiErrorKind::HumanRequired,
        403 => ApiErrorKind::PermissionDenied,
        404 => ApiErrorKind::NotFound,
        409 => ApiErrorKind::Conflict,
        412 => ApiErrorKind::PreconditionFailed,
        422 => ApiErrorKind::Validation,
        428 => ApiErrorKind::StepUpRequired,
        429 => ApiErrorKind::RateLimit,
        500.. => ApiErrorKind::Server,
        _ => ApiErrorKind::Other,
    }
}

fn default_slug(status: u16) -> &'static str {
    match status {
        400 => "bad_request",
        401 => "unauthenticated",
        402 => "payment_required",
        403 => "forbidden",
        404 => "not_found",
        409 => "conflict",
        412 => "precondition_failed",
        422 => "validation",
        428 => "step_up_required",
        429 => "rate_limited",
        500.. => "internal",
        _ => "error",
    }
}

/// Lê `Retry-After` em segundos ou como data HTTP.
pub(crate) fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    let value = headers.get("retry-after")?.to_str().ok()?.trim();
    if let Ok(seconds) = value.parse::<f64>() {
        return Duration::try_from_secs_f64(seconds.max(0.0)).ok();
    }
    let date = chrono::DateTime::parse_from_rfc2822(value).ok()?;
    let wait = date.with_timezone(&chrono::Utc) - chrono::Utc::now();
    Some(wait.to_std().unwrap_or(Duration::ZERO))
}
