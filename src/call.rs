//! Uma chamada: montagem, envio, repetição e leitura da resposta.

use std::fmt;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{Method, StatusCode, Url};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::client::{Ferrazio, header_name, header_value};
use crate::error::{ApiError, Error, Result, is_edge_status, parse_retry_after};
use crate::wire::ParamText;

/// O mesmo conjunto que `encodeURIComponent` deixa como está.
pub(crate) const SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// Ajustes de uma chamada só.
///
/// ```
/// use std::time::Duration;
/// let opcoes = ferrazio::RequestOptions::new()
///     .organization_id("123")
///     .timeout(Duration::from_secs(5));
/// ```
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct RequestOptions {
    headers: Vec<(String, HeaderText)>,
    organization_id: Option<String>,
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    idempotent: bool,
}

#[derive(Clone)]
struct HeaderText(String);
impl fmt::Debug for HeaderText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl RequestOptions {
    /// Sem nenhum ajuste.
    pub fn new() -> Self {
        Self::default()
    }

    /// Cabeçalho desta chamada. Um `Authorization` aqui vale mais que a credencial do cliente.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), HeaderText(value.into())));
        self
    }

    /// Organização desta chamada.
    pub fn organization_id(mut self, organization_id: impl Into<String>) -> Self {
        self.organization_id = Some(organization_id.into());
        self
    }

    /// Prazo de cada tentativa. Zero desliga.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Quantas vezes repetir se falhar.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = Some(max_retries);
        self
    }

    /// Diz que repetir esta escrita é seguro. Sem isso, `POST`, `PUT`, `PATCH` e
    /// `DELETE` não são repetidos em falha de rede nem em 5xx. Use só quando a
    /// rota descarta repetição.
    pub fn idempotent(mut self, idempotent: bool) -> Self {
        self.idempotent = idempotent;
        self
    }
}

/// Conteúdo binário de um envio.
pub struct Upload(UploadKind);

enum UploadKind {
    Bytes(Bytes),
    Stream(reqwest::Body),
}

impl Upload {
    /// Envio em fluxo, para arquivo grande. Não pode ser repetido em caso de falha.
    pub fn stream(body: impl Into<reqwest::Body>) -> Self {
        Upload(UploadKind::Stream(body.into()))
    }
}

impl<T: Into<Bytes>> From<T> for Upload {
    fn from(bytes: T) -> Self {
        Upload(UploadKind::Bytes(bytes.into()))
    }
}

/// Arquivo de um envio `multipart/form-data`.
#[derive(Debug, Clone)]
#[must_use]
pub struct FilePart {
    name: String,
    content_type: String,
    bytes: Bytes,
}

impl FilePart {
    /// Arquivo com o nome dado, tipo `application/octet-stream`.
    pub fn new(name: impl Into<String>, bytes: impl Into<Bytes>) -> Self {
        FilePart {
            name: name.into(),
            content_type: "application/octet-stream".into(),
            bytes: bytes.into(),
        }
    }

    /// Tipo do arquivo, como `application/pdf`.
    pub fn content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = content_type.into();
        self
    }
}

#[derive(Clone)]
enum Body {
    Empty,
    Bytes(Bytes, HeaderValue),
    /// Sai uma vez só.
    Stream(Arc<Mutex<Option<reqwest::Body>>>),
}

#[derive(Clone)]
pub(crate) struct Request {
    method: Method,
    /// Modelo da rota, com `{parâmetros}`, para mensagens.
    route: Arc<str>,
    path: String,
    query: Vec<(String, String)>,
    headers: Vec<(&'static str, String)>,
    body: Body,
    auth: bool,
    /// Entrega a resposta sem ler o corpo.
    raw: bool,
    options: RequestOptions,
    /// Problema visto na montagem, devolvido no envio.
    problem: Option<String>,
}

/// Resposta entregue sem interpretação: arquivo, fluxo de eventos ou redirecionamento.
#[derive(Debug)]
pub struct RawResponse(reqwest::Response);

impl RawResponse {
    /// Status HTTP.
    pub fn status(&self) -> StatusCode {
        self.0.status()
    }

    /// Cabeçalhos.
    pub fn headers(&self) -> &HeaderMap {
        self.0.headers()
    }

    /// `Content-Type`, se veio.
    pub fn content_type(&self) -> Option<&str> {
        self.0.headers().get("content-type")?.to_str().ok()
    }

    /// Destino de um redirecionamento.
    pub fn location(&self) -> Option<&str> {
        self.0.headers().get("location")?.to_str().ok()
    }

    /// Lê o corpo inteiro. O prazo da chamada não vale aqui: já terminou nos cabeçalhos.
    pub async fn bytes(self) -> Result<Bytes> {
        self.0
            .bytes()
            .await
            .map_err(|error| connection(error, "conexão perdida durante a resposta"))
    }

    /// Próximo pedaço do corpo; `None` no fim. Serve para arquivo grande e fluxo de eventos.
    pub async fn chunk(&mut self) -> Result<Option<Bytes>> {
        self.0
            .chunk()
            .await
            .map_err(|error| connection(error, "conexão perdida durante a resposta"))
    }

    /// A resposta da biblioteca HTTP.
    pub fn into_inner(self) -> reqwest::Response {
        self.0
    }
}

enum Reply {
    Raw(reqwest::Response),
    Read {
        status: StatusCode,
        headers: HeaderMap,
        body: Bytes,
    },
}

type Decoder<T> = fn(Reply) -> Result<T, String>;

/// Uma chamada pronta para sair. Nada é enviado antes de [`send`](Self::send).
#[must_use = "a chamada só sai com .send().await"]
pub struct Call<T> {
    client: Ferrazio,
    request: Request,
    decoder: Decoder<T>,
    output: PhantomData<fn() -> T>,
}

impl<T> Clone for Call<T> {
    fn clone(&self) -> Self {
        Call {
            client: self.client.clone(),
            request: self.request.clone(),
            decoder: self.decoder,
            output: PhantomData,
        }
    }
}

impl<T> fmt::Debug for Call<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Call({} {})", self.request.method, self.request.route)
    }
}

impl<T: DeserializeOwned> Call<T> {
    pub(crate) fn json(
        client: &Ferrazio,
        method: Method,
        route: &'static str,
        params: &[&dyn ParamText],
    ) -> Self {
        Self::build(client, method, route, params, decode_json)
    }

    pub(crate) fn custom(client: &Ferrazio, method: Method, path: String) -> Self {
        let mut call = Self::build(client, method, "", &[], decode_json);
        if !path.starts_with('/') || path.contains(['?', '#']) {
            call.fail("o caminho deve começar com / e não pode ter ? nem #; use .query()".into());
        }
        call.request.route = path.as_str().into();
        call.request.path = path;
        call
    }
}

impl<T: DeserializeOwned> Call<Option<T>> {
    /// Rota que pode responder sem corpo.
    pub(crate) fn json_or_empty(
        client: &Ferrazio,
        method: Method,
        route: &'static str,
        params: &[&dyn ParamText],
    ) -> Self {
        Self::build(client, method, route, params, |reply| match &reply {
            Reply::Read { body, .. } if body.is_empty() => Ok(None),
            _ => decode_json(reply).map(Some),
        })
    }
}

impl Call<()> {
    pub(crate) fn empty(
        client: &Ferrazio,
        method: Method,
        route: &'static str,
        params: &[&dyn ParamText],
    ) -> Self {
        Self::build(client, method, route, params, |_| Ok(()))
    }
}

impl Call<String> {
    pub(crate) fn text(
        client: &Ferrazio,
        method: Method,
        route: &'static str,
        params: &[&dyn ParamText],
    ) -> Self {
        Self::build(client, method, route, params, |reply| match reply {
            Reply::Read { body, .. } => Ok(String::from_utf8_lossy(&body).into_owned()),
            Reply::Raw(_) => Err("a resposta não foi lida".into()),
        })
    }
}

impl Call<RawResponse> {
    pub(crate) fn raw(
        client: &Ferrazio,
        method: Method,
        route: &'static str,
        params: &[&dyn ParamText],
    ) -> Self {
        let mut call = Self::build(client, method, route, params, decode_raw);
        call.request.raw = true;
        call
    }
}

fn decode_raw(reply: Reply) -> Result<RawResponse, String> {
    match reply {
        Reply::Raw(response) => Ok(RawResponse(response)),
        Reply::Read { .. } => Err("a resposta já foi lida".into()),
    }
}

fn decode_json<T: DeserializeOwned>(reply: Reply) -> Result<T, String> {
    match reply {
        Reply::Read { body, .. } if body.is_empty() => {
            // Um tipo que aceita `null` também aceita a falta de corpo.
            serde_json::from_slice(b"null").map_err(|_| "a resposta veio sem corpo".into())
        }
        Reply::Read { body, .. } => {
            serde_json::from_slice(&body).map_err(|error| without_content(&error))
        }
        Reply::Raw(_) => Err("a resposta não foi lida".into()),
    }
}

/// O texto do serde cita o valor recebido, que pode ser um segredo. Fica só o
/// que era esperado e a posição.
fn without_content(error: &serde_json::Error) -> String {
    let text = error.to_string();
    if !text.starts_with("invalid ") {
        return text;
    }
    match text.rsplit_once(", expected ") {
        Some((_, expected)) => format!("o valor não é do tipo esperado: {expected}"),
        None => format!(
            "valor inválido na linha {}, coluna {}",
            error.line(),
            error.column()
        ),
    }
}

impl<T> Call<T> {
    fn build(
        client: &Ferrazio,
        method: Method,
        route: &'static str,
        params: &[&dyn ParamText],
        decoder: Decoder<T>,
    ) -> Self {
        let mut problem = None;
        let path = fill(route, params).unwrap_or_else(|error| {
            problem = Some(error);
            String::new()
        });
        Call {
            client: client.clone(),
            request: Request {
                method,
                route: route.into(),
                path,
                query: Vec::new(),
                headers: Vec::new(),
                body: Body::Empty,
                auth: true,
                raw: false,
                options: RequestOptions::default(),
                problem,
            },
            decoder,
            output: PhantomData,
        }
    }

    fn fail(&mut self, problem: String) {
        self.request.problem.get_or_insert(problem);
    }

    /// Rota pública: sai sem credencial.
    pub(crate) fn public(mut self) -> Self {
        self.request.auth = false;
        self
    }

    pub(crate) fn set_query(&mut self, name: &str, value: &dyn ParamText) {
        self.request.query.retain(|(key, _)| key != name);
        self.request
            .query
            .push((name.to_owned(), value.param_text()));
    }

    /// Lista: repete a chave.
    pub(crate) fn set_query_list<V: ParamText>(
        &mut self,
        name: &str,
        values: impl IntoIterator<Item = V>,
    ) {
        self.request.query.retain(|(key, _)| key != name);
        for value in values {
            self.request
                .query
                .push((name.to_owned(), value.param_text()));
        }
    }

    pub(crate) fn set_header(&mut self, name: &'static str, value: &str) {
        self.request.headers.push((name, value.to_owned()));
    }

    pub(crate) fn set_json<B: Serialize + ?Sized>(&mut self, body: &B) {
        match serde_json::to_vec(body) {
            Ok(bytes) => {
                self.request.body =
                    Body::Bytes(bytes.into(), HeaderValue::from_static("application/json"));
            }
            Err(error) => self.fail(format!("o corpo não pôde ser escrito em JSON: {error}")),
        }
    }

    pub(crate) fn set_form<B: Serialize>(&mut self, body: &B) {
        let fields = match serde_json::to_value(body) {
            Ok(serde_json::Value::Object(fields)) => fields,
            _ => return self.fail("o corpo do formulário precisa ser um objeto".into()),
        };
        let mut form = form_urlencoded::Serializer::new(String::new());
        for (name, value) in &fields {
            let items = match value {
                serde_json::Value::Array(items) => items.as_slice(),
                single => std::slice::from_ref(single),
            };
            for item in items {
                match item {
                    serde_json::Value::Null => {}
                    serde_json::Value::String(text) => {
                        form.append_pair(name, text);
                    }
                    other => {
                        form.append_pair(name, &other.to_string());
                    }
                }
            }
        }
        self.request.body = Body::Bytes(
            form.finish().into(),
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
    }

    pub(crate) fn set_upload(&mut self, upload: Upload) {
        self.request.body = match upload.0 {
            UploadKind::Bytes(bytes) => {
                Body::Bytes(bytes, HeaderValue::from_static("application/octet-stream"))
            }
            UploadKind::Stream(body) => Body::Stream(Arc::new(Mutex::new(Some(body)))),
        };
    }

    pub(crate) fn set_multipart<M: Serialize>(&mut self, meta: Option<&M>, file: FilePart) {
        let meta = match meta.map(serde_json::to_vec).transpose() {
            Ok(meta) => meta,
            Err(error) => {
                return self.fail(format!("`meta` não pôde ser escrito em JSON: {error}"));
            }
        };
        if file.content_type.contains(['\r', '\n']) {
            return self.fail("o tipo do arquivo tem quebra de linha".into());
        }
        let boundary = loop {
            let candidate = format!("ferrazio-{:032x}", fastrand::u128(..));
            let taken = |part: &[u8]| {
                part.windows(candidate.len())
                    .any(|window| window == candidate.as_bytes())
            };
            if !taken(&file.bytes) && !meta.as_deref().is_some_and(taken) {
                break candidate;
            }
        };
        let name = file
            .name
            .replace('\r', "%0D")
            .replace('\n', "%0A")
            .replace('"', "%22");
        let mut body = Vec::with_capacity(file.bytes.len() + 512);
        if let Some(meta) = meta {
            body.extend_from_slice(
                format!(
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"meta\"\r\n\
                     Content-Type: application/json\r\n\r\n"
                )
                .as_bytes(),
            );
            body.extend_from_slice(&meta);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; \
                 filename=\"{name}\"\r\nContent-Type: {}\r\n\r\n",
                file.content_type
            )
            .as_bytes(),
        );
        body.extend_from_slice(&file.bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        match HeaderValue::from_str(&format!("multipart/form-data; boundary={boundary}")) {
            Ok(content_type) => self.request.body = Body::Bytes(body.into(), content_type),
            Err(_) => self.fail("o envio não pôde ser montado".into()),
        }
    }

    /// Ajustes só desta chamada.
    pub fn options(mut self, options: RequestOptions) -> Self {
        self.request.options = options;
        self
    }

    /// Acrescenta um parâmetro à query. Repita a chave para mandar uma lista.
    pub fn query(mut self, name: impl Into<String>, value: impl fmt::Display) -> Self {
        self.request.query.push((name.into(), value.to_string()));
        self
    }

    /// Corpo em JSON.
    pub fn body<B: Serialize + ?Sized>(mut self, body: &B) -> Self {
        self.set_json(body);
        self
    }

    /// Envia, repete se for o caso e devolve a resposta.
    pub async fn send(self) -> Result<T> {
        let route = |request: &Request| format!("{} {}", request.method, request.route);
        let reply = execute(&self.client, &self.request).await?;
        let status = match &reply {
            Reply::Raw(response) => response.status(),
            Reply::Read { status, .. } => *status,
        };
        (self.decoder)(reply).map_err(|message| Error::Decode {
            route: route(&self.request),
            status: status.as_u16(),
            message,
        })
    }

    /// Envia e devolve a resposta sem interpretar o corpo. Erro da API continua sendo erro.
    pub async fn send_raw(mut self) -> Result<RawResponse> {
        self.request.raw = true;
        match execute(&self.client, &self.request).await? {
            Reply::Raw(response) => Ok(RawResponse(response)),
            Reply::Read { status, .. } => Err(Error::Decode {
                route: format!("{} {}", self.request.method, self.request.route),
                status: status.as_u16(),
                message: "a resposta já foi lida".into(),
            }),
        }
    }
}

/// Preenche o modelo da rota. Valor vazio ou `.`/`..` mudaria a rota e é recusado.
fn fill(route: &str, params: &[&dyn ParamText]) -> Result<String, String> {
    let mut path = String::with_capacity(route.len() + 24 * params.len());
    let mut params = params.iter();
    let mut rest = route;
    while let Some((before, after)) = rest.split_once('{') {
        let (name, after) = after.split_once('}').unwrap_or((after, ""));
        let value = params
            .next()
            .map(|param| param.param_text())
            .unwrap_or_default();
        if value.is_empty() {
            return Err(format!("o parâmetro `{name}` de {route} está vazio"));
        }
        let dots = value.to_ascii_lowercase().replace("%2e", ".");
        if dots == "." || dots == ".." {
            return Err(format!(
                "o parâmetro `{name}` de {route} não pode ser {value:?}: mudaria a rota"
            ));
        }
        path.push_str(before);
        path.extend(utf8_percent_encode(&value, SEGMENT));
        rest = after;
    }
    path.push_str(rest);
    Ok(path)
}

/// Monta o erro de conexão sem o endereço, que pode levar dados na query.
fn connection(error: reqwest::Error, what: &str) -> Error {
    let source = error.without_url();
    let mut message = format!("{what}: {source}");
    let mut cause = std::error::Error::source(&source);
    while let Some(inner) = cause {
        message = format!("{message}: {inner}");
        cause = inner.source();
    }
    Error::Connection { message, source }
}

fn backoff(attempt: u32) -> Duration {
    let ceiling = 500_u64
        .saturating_mul(2_u64.saturating_pow(attempt))
        .min(8_000);
    Duration::from_millis(ceiling / 2 + fastrand::u64(0..=ceiling / 2))
}

async fn execute(client: &Ferrazio, request: &Request) -> Result<Reply> {
    if let Some(problem) = &request.problem {
        return Err(Error::InvalidRequest(problem.clone()));
    }
    let config = &client.config;
    let options = &request.options;
    let mut url = Url::parse(&format!("{}{}", config.base_url, request.path))
        .map_err(|_| Error::InvalidRequest("o caminho da chamada é inválido".into()))?;
    if !request.query.is_empty() {
        url.query_pairs_mut().extend_pairs(&request.query);
    }

    let mut headers = config.headers.clone();
    if request.auth
        && let Some(credential) = config.token.as_ref().or(config.api_key.as_ref())
    {
        headers.insert("authorization", credential.clone());
    }
    if let Body::Bytes(_, content_type) = &request.body {
        headers.insert("content-type", content_type.clone());
    } else if let Body::Stream(_) = &request.body {
        headers.insert(
            "content-type",
            HeaderValue::from_static("application/octet-stream"),
        );
    }
    if let Some(id) = &options.organization_id {
        headers.insert(
            "x-organization-id",
            header_value("id da organização", id, false)?,
        );
    } else if let Some(id) = &config.organization_id {
        headers.insert("x-organization-id", id.clone());
    }
    for (name, value) in &request.headers {
        headers.insert(*name, header_value(name, value, true)?);
    }
    let mut own_credential = false;
    for (name, value) in &options.headers {
        let key = header_name(name)?;
        own_credential |= key == "authorization";
        headers.insert(key, header_value(name, &value.0, true)?);
    }

    let access = config
        .access
        .as_ref()
        .filter(|_| request.auth && !own_credential);
    let mut bearer = match access {
        Some(access) => {
            let token = access.current().await?;
            headers.insert("authorization", bearer_header(&token)?);
            token
        }
        None => String::new(),
    };

    let replayable = !matches!(request.body, Body::Stream(_));
    let safe = matches!(request.method, Method::GET | Method::HEAD | Method::OPTIONS);
    let can_repeat = replayable && (safe || options.idempotent);
    let max_retries = options.max_retries.unwrap_or(config.max_retries);
    let timeout = options.timeout.unwrap_or(config.timeout);
    let mut renewed = false;
    let mut attempt = 0;
    loop {
        let last = attempt >= max_retries;
        let sent = send_once(client, request, url.clone(), headers.clone());
        let reply = if timeout.is_zero() {
            sent.await
        } else {
            tokio::time::timeout(timeout, sent)
                .await
                .unwrap_or(Err(Error::Timeout(timeout)))
        };
        let (status, reply_headers, body) = match reply {
            Ok(Reply::Read {
                status,
                headers,
                body,
            }) if !status.is_success() => (status.as_u16(), headers, body),
            Ok(reply) => return Ok(reply),
            Err(Error::Connection { .. } | Error::Timeout(_)) if can_repeat && !last => {
                tokio::time::sleep(backoff(attempt)).await;
                attempt += 1;
                continue;
            }
            Err(error) => return Err(error),
        };

        // Um 429 é recusado antes de qualquer efeito: repetir é seguro em todo método.
        let retryable = replayable
            && (status == 429
                || can_repeat && (matches!(status, 502..=504) || is_edge_status(status)));
        let wait = parse_retry_after(&reply_headers).unwrap_or_else(|| backoff(attempt));
        if retryable && !last && wait <= config.max_retry_after {
            tokio::time::sleep(wait).await;
            attempt += 1;
            continue;
        }

        let error = ApiError::new(
            status,
            request.method.as_str(),
            &request.path,
            reply_headers,
            &body,
        );
        if let Some(access) = access
            && error.kind == crate::ApiErrorKind::TokenExpired
            && replayable
            && !renewed
            && let Some(token) = access.renew(&bearer).await?
        {
            headers.insert("authorization", bearer_header(&token)?);
            bearer = token;
            renewed = true;
            continue;
        }
        return Err(Error::Api(Box::new(error)));
    }
}

fn bearer_header(token: &str) -> Result<HeaderValue> {
    header_value("token de acesso", &format!("Bearer {token}"), true)
}

/// Uma ida à API. Lê o corpo, menos quando a chamada quer a resposta crua.
async fn send_once(
    client: &Ferrazio,
    request: &Request,
    url: Url,
    headers: HeaderMap,
) -> Result<Reply> {
    let mut builder = client
        .config
        .http
        .request(request.method.clone(), url)
        .headers(headers);
    match &request.body {
        Body::Empty => {}
        Body::Bytes(bytes, _) => builder = builder.body(bytes.clone()),
        Body::Stream(stream) => {
            let body = stream.lock().ok().and_then(|mut body| body.take());
            builder =
                builder.body(body.ok_or_else(|| {
                    Error::InvalidRequest("este envio em fluxo já foi usado".into())
                })?);
        }
    }
    let response = builder
        .send()
        .await
        .map_err(|error| connection(error, "não foi possível falar com a API"))?;
    let status = response.status();
    if request.raw && (status.is_success() || status.is_redirection()) {
        return Ok(Reply::Raw(response));
    }
    let headers = response.headers().clone();
    let body = match response.bytes().await {
        Ok(body) => body,
        // O status de erro já diz o que houve, mesmo sem o corpo.
        Err(_) if !status.is_success() => Bytes::new(),
        Err(error) => return Err(connection(error, "conexão perdida durante a resposta")),
    };
    Ok(Reply::Read {
        status,
        headers,
        body,
    })
}

/// Declara o construtor de uma operação que tem parâmetros opcionais.
///
/// `#[inline]` aqui e nos métodos gerados adia a compilação para quem usa: sem isso, a
/// biblioteca com todos os módulos passa de 6 GB de memória ao compilar.
macro_rules! operation {
    ($(#[$meta:meta])* $name:ident -> $output:ty) => {
        $(#[$meta])*
        #[derive(Debug, Clone)]
        #[must_use = "a chamada só sai com .send().await"]
        pub struct $name(pub(crate) $crate::Call<$output>);

        impl $name {
            /// Ajustes só desta chamada.
            #[inline]
            pub fn options(self, options: $crate::RequestOptions) -> Self {
                Self(self.0.options(options))
            }

            /// Envia, repete se for o caso e devolve a resposta.
            #[inline]
            pub async fn send(self) -> $crate::Result<$output> {
                self.0.send().await
            }

            /// A chamada genérica, para acrescentar o que o SDK ainda não conhece.
            #[inline]
            pub fn into_call(self) -> $crate::Call<$output> {
                self.0
            }
        }
    };
}

/// Acrescenta a caminhada por páginas a uma operação.
macro_rules! paginated {
    ($name:ident, $page:ty) => {
        impl $name {
            /// Percorre as páginas, uma por vez.
            #[inline]
            pub fn pages(self) -> $crate::Pages<$page> {
                $crate::Pages::new(self.0)
            }
        }
    };
    ($name:ident, $page:ty, items) => {
        $crate::call::paginated!($name, $page);
        impl $name {
            /// Percorre todos os itens, buscando a página seguinte só quando precisa.
            #[inline]
            pub fn all(self) -> $crate::Items<$page> {
                self.pages().items()
            }
        }
    };
}

pub(crate) use {operation, paginated};
