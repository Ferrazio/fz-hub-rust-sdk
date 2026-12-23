//! Apoio dos testes: servidor local, amostras da especificação e conferência.

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, LazyLock, Mutex};

use ferrazio::{Ferrazio, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

// ------------------------------------------------------------------ servidor

/// Requisição que chegou ao servidor.
#[derive(Debug, Clone)]
pub struct Received {
    pub method: String,
    pub path: String,
    pub query: Vec<String>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Received {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("corpo em JSON")
    }
}

/// Resposta combinada.
#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Espera antes de responder.
    pub delay_ms: u64,
    /// Fecha a conexão sem responder.
    pub hang_up: bool,
}

impl Reply {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Reply {
            status,
            headers: Vec::new(),
            body: body.into(),
            delay_ms: 0,
            hang_up: false,
        }
    }

    pub fn json(status: u16, body: Value) -> Self {
        Reply::new(status, body.to_string()).header("content-type", "application/json")
    }

    pub fn hang_up() -> Self {
        Reply {
            hang_up: true,
            ..Reply::new(500, "")
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn delay(mut self, ms: u64) -> Self {
        self.delay_ms = ms;
        self
    }
}

type Handler = Box<dyn FnMut(&Received) -> Reply + Send>;

struct Shared {
    handler: Mutex<Handler>,
    received: Mutex<Vec<Received>>,
}

/// Servidor HTTP/1.1 mínimo numa porta livre.
#[derive(Clone)]
pub struct Server {
    pub url: String,
    shared: Arc<Shared>,
}

impl Server {
    pub async fn start(handler: impl FnMut(&Received) -> Reply + Send + 'static) -> Server {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("porta livre");
        let url = format!("http://{}", listener.local_addr().expect("endereço"));
        let shared = Arc::new(Shared {
            handler: Mutex::new(Box::new(handler)),
            received: Mutex::default(),
        });
        let served = shared.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(stream, served.clone()));
            }
        });
        Server { url, shared }
    }

    /// Responde na ordem dada; a última se repete.
    pub async fn replies(replies: impl IntoIterator<Item = Reply>) -> Server {
        let replies: Vec<Reply> = replies.into_iter().collect();
        let mut next = 0;
        Server::start(move |_| {
            let reply = replies[next.min(replies.len() - 1)].clone();
            next += 1;
            reply
        })
        .await
    }

    pub fn set(&self, handler: impl FnMut(&Received) -> Reply + Send + 'static) {
        *self.shared.handler.lock().unwrap() = Box::new(handler);
    }

    pub fn received(&self) -> Vec<Received> {
        self.shared.received.lock().unwrap().clone()
    }

    pub fn take(&self) -> Vec<Received> {
        std::mem::take(&mut self.shared.received.lock().unwrap())
    }

    pub fn client(&self) -> Ferrazio {
        Ferrazio::builder()
            .api_key("fz_teste")
            .base_url(&self.url)
            .build()
            .expect("cliente")
    }
}

async fn serve(mut stream: TcpStream, shared: Arc<Shared>) {
    let mut buffer = Vec::new();
    while let Some(request) = read_request(&mut stream, &mut buffer).await {
        let reply = (shared.handler.lock().unwrap())(&request);
        shared.received.lock().unwrap().push(request);
        if reply.hang_up {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(reply.delay_ms)).await;
        let mut head = format!("HTTP/1.1 {} X\r\n", reply.status);
        for (name, value) in &reply.headers {
            head += &format!("{name}: {value}\r\n");
        }
        let has_length = reply
            .headers
            .iter()
            .any(|(name, _)| name == "content-length");
        if reply.status != 204 && reply.status != 304 && !has_length {
            head += &format!("content-length: {}\r\n", reply.body.len());
        }
        head += "\r\n";
        if stream.write_all(head.as_bytes()).await.is_err()
            || stream.write_all(&reply.body).await.is_err()
            || has_length
        {
            return;
        }
    }
}

async fn read_request(stream: &mut TcpStream, buffer: &mut Vec<u8>) -> Option<Received> {
    let end = loop {
        if let Some(at) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
            break at;
        }
        if stream.read_buf(buffer).await.ok()? == 0 {
            return None;
        }
    };
    let head = String::from_utf8_lossy(&buffer[..end]).into_owned();
    buffer.drain(..end + 4);
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_owned();
    let target = first.next()?.to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let find = |name: &str| {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, v)| v.clone())
    };
    let body = if find("transfer-encoding").is_some() {
        let mut out = Vec::new();
        loop {
            let at = loop {
                if let Some(at) = buffer.windows(2).position(|window| window == b"\r\n") {
                    break at;
                }
                if stream.read_buf(buffer).await.ok()? == 0 {
                    return None;
                }
            };
            let size = usize::from_str_radix(std::str::from_utf8(&buffer[..at]).ok()?, 16).ok()?;
            buffer.drain(..at + 2);
            while buffer.len() < size + 2 {
                if stream.read_buf(buffer).await.ok()? == 0 {
                    return None;
                }
            }
            out.extend(buffer.drain(..size));
            buffer.drain(..2);
            if size == 0 {
                break out;
            }
        }
    } else {
        let length = find("content-length")
            .and_then(|text| text.parse().ok())
            .unwrap_or(0);
        while buffer.len() < length {
            if stream.read_buf(buffer).await.ok()? == 0 {
                return None;
            }
        }
        buffer.drain(..length).collect()
    };
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    Some(Received {
        method,
        path: path.to_owned(),
        query: query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(str::to_owned)
            .collect(),
        headers,
        body,
    })
}

// ------------------------------------------------------------------ amostras

static SPEC: LazyLock<Value> = LazyLock::new(|| {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/openapi/openapi.json");
    serde_json::from_slice(&std::fs::read(path).expect("openapi/openapi.json")).expect("JSON")
});

const INSTANT: &str = "2026-01-02T03:04:05Z";

pub fn date() -> ferrazio::NaiveDate {
    "2026-01-02".parse().unwrap()
}

pub fn instant() -> ferrazio::DateTime<ferrazio::Utc> {
    INSTANT.parse().unwrap()
}

pub fn decimal() -> ferrazio::Decimal {
    "1.23".parse().unwrap()
}

fn schema(name: &str) -> &'static Value {
    let found = &SPEC["components"]["schemas"][name];
    assert!(found.is_object(), "esquema inexistente: {name}");
    found
}

/// Quanto preencher numa amostra.
#[derive(Clone, Copy, PartialEq)]
enum Fill {
    /// Todos os campos.
    Full,
    /// Só os obrigatórios, com `null` onde couber.
    Minimal,
}

/// Amostras do esquema: mais de uma quando há união.
fn samples(schema_: &Value, fill: Fill) -> Vec<Value> {
    let types: Vec<&str> = match &schema_["type"] {
        Value::String(one) => vec![one],
        Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    if fill == Fill::Minimal && types.contains(&"null") {
        return vec![Value::Null];
    }
    if let Some(reference) = schema_["$ref"].as_str() {
        return samples(schema(reference.rsplit('/').next().unwrap()), fill);
    }
    if let Some(options) = schema_["oneOf"].as_array() {
        if fill == Fill::Minimal && options.iter().any(|option| option["type"] == "null") {
            return vec![Value::Null];
        }
        let tag = schema_["discriminator"]["propertyName"].as_str();
        let mapping = schema_["discriminator"]["mapping"].as_object();
        return options
            .iter()
            .filter(|option| option["type"] != "null")
            .flat_map(|option| {
                let mut found = samples(option, fill);
                let mark = mapping.and_then(|mapping| {
                    mapping
                        .iter()
                        .find(|(_, target)| **target == option["$ref"])
                });
                if let (Some(tag), Some((mark, _))) = (tag, mark) {
                    found
                        .iter_mut()
                        .for_each(|sample| sample[tag] = json!(mark));
                }
                found
            })
            .collect();
    }
    if let Some(options) = schema_["anyOf"].as_array() {
        return samples(&options[0], fill);
    }
    if let Some(parts) = schema_["allOf"].as_array() {
        let mut out = samples(&parts[0], fill).remove(0);
        for part in &parts[1..] {
            if let (Value::Object(all), Value::Object(more)) =
                (&mut out, samples(part, fill).remove(0))
            {
                all.extend(more);
            }
        }
        return vec![out];
    }
    if let Some(values) = schema_["enum"].as_array() {
        return vec![
            values
                .iter()
                .find(|value| !value.is_null())
                .unwrap()
                .clone(),
        ];
    }
    let first = |schema_: &Value| samples(schema_, fill).remove(0);
    let one = match types.iter().find(|name| **name != "null") {
        None => json!({"livre": [1, "a"]}),
        Some(&"string") => match schema_["format"].as_str() {
            Some("decimal") => json!("1.23"),
            Some("date-time") => json!(INSTANT),
            Some("date") => json!("2026-01-02"),
            _ => json!("s 1"),
        },
        Some(&"integer") if schema_["format"] == "int64" => json!(9_007_199_254_740_993_i64),
        Some(&"integer") => json!(7),
        Some(&"number") => json!(1.5),
        Some(&"boolean") => json!(true),
        Some(&"array") if fill == Fill::Minimal => json!([]),
        Some(&"array") => Value::Array(samples(&schema_["items"], fill)),
        Some(&"object") => {
            let mut out = Map::new();
            let required = schema_["required"].as_array();
            if let Some(properties) = schema_["properties"].as_object() {
                for (name, property) in properties {
                    let needed =
                        required.is_some_and(|names| names.iter().any(|item| item == name));
                    if fill == Fill::Full || needed {
                        out.insert(name.clone(), first(property));
                    }
                }
            } else if fill == Fill::Full && schema_["additionalProperties"].is_object() {
                out.insert("chave".into(), first(&schema_["additionalProperties"]));
            }
            Value::Object(out)
        }
        Some(other) => panic!("tipo sem amostra: {other}"),
    };
    vec![one]
}

/// Amostra completa de um esquema, já no tipo do SDK.
pub fn sample<T: DeserializeOwned>(name: &str) -> T {
    serde_json::from_value(samples(schema(name), Fill::Full).remove(0))
        .unwrap_or_else(|error| panic!("amostra de {name}: {error}"))
}

// ------------------------------------------------------------------ contrato

type Outcome = Pin<Box<dyn Future<Output = Result<()>> + Send>>;

/// Junta as diferenças e falha no fim, com todas de uma vez.
pub struct Contract {
    server: Option<Server>,
    problems: Vec<String>,
}

impl Contract {
    pub fn shapes() -> Self {
        Contract {
            server: None,
            problems: Vec::new(),
        }
    }

    pub async fn calls() -> Self {
        Contract {
            server: Some(Server::replies([Reply::new(500, "")]).await),
            problems: Vec::new(),
        }
    }

    /// O JSON da especificação entra no tipo e sai igual.
    pub fn shape<T: Serialize + DeserializeOwned>(&mut self, name: &str) {
        for fill in [Fill::Full, Fill::Minimal] {
            for expected in samples(schema(name), fill) {
                match serde_json::from_value::<T>(expected.clone()).and_then(serde_json::to_value) {
                    Ok(found) if found == expected => {}
                    Ok(found) => self
                        .problems
                        .push(format!("{name}\n  esperado {expected}\n  veio     {found}")),
                    Err(error) => self.problems.push(format!("{name}: {error}\n  {expected}")),
                }
            }
        }
    }

    /// Faz a chamada e confere rota, query, cabeçalhos, credencial, corpo e resposta.
    pub async fn call(
        &mut self,
        method: &str,
        route: &str,
        path: &str,
        query: &[&str],
        headers: &[&str],
        run: impl FnOnce(Ferrazio) -> Outcome,
    ) {
        let label = format!("{method} {route}");
        let operation = &SPEC["paths"][route][method.to_ascii_lowercase()];
        assert!(operation.is_object(), "{label} não está na especificação");
        let server = self.server.clone().expect("servidor");
        let reply = reply_for(operation);
        server.set(move |_| reply.clone());
        server.take();
        let mut wrong = Vec::new();
        if let Err(error) = run(server.client()).await {
            wrong.push(format!("resultado: {error}"));
        }
        let received = server.take();
        let [request] = &received[..] else {
            self.problems.push(format!(
                "{label}: {} requisições; {wrong:?}",
                received.len()
            ));
            return;
        };
        if request.method != method || request.path != path {
            wrong.push(format!(
                "foi para {} {} em vez de {path}",
                request.method, request.path
            ));
        }
        let decoded = |pair: &str| form_urlencoded(pair);
        let sent: BTreeSet<String> = request.query.iter().map(|pair| decoded(pair)).collect();
        let expected: BTreeSet<String> = query.iter().map(|pair| (*pair).to_owned()).collect();
        if sent != expected {
            wrong.push(format!("query {sent:?} em vez de {expected:?}"));
        }
        for name in headers {
            if request.header(name).is_none() {
                wrong.push(format!("faltou o cabeçalho {name}"));
            }
        }
        let secured = operation["security"]
            .as_array()
            .is_some_and(|list| !list.is_empty());
        if request.header("authorization").is_some() != secured {
            wrong.push(format!(
                "credencial enviada: {}; exigida: {secured}",
                !secured
            ));
        }
        if let Some(content) = operation["requestBody"]["content"].as_object() {
            let (mime, media) = content.iter().next().unwrap();
            let sent = request.header("content-type").unwrap_or_default();
            if !sent.starts_with(mime.as_str()) {
                wrong.push(format!("corpo {sent:?} em vez de {mime}"));
            } else if mime == "application/json" {
                let sent = request.json();
                if !samples(&media["schema"], Fill::Full).contains(&sent)
                    && !matches!(sent, Value::String(_))
                    && !sent.is_array()
                {
                    wrong.push(format!("corpo {sent}"));
                }
            } else if request.body.is_empty() {
                wrong.push("corpo vazio".into());
            }
        } else if !request.body.is_empty() {
            wrong.push("corpo inesperado".into());
        }
        if !wrong.is_empty() {
            self.problems.push(format!("{label}: {}", wrong.join("; ")));
        }
    }

    pub fn finish(self) {
        assert!(
            self.problems.is_empty(),
            "{} diferenças:\n{}",
            self.problems.len(),
            self.problems.join("\n")
        );
    }
}

/// `chave=valor` sem a codificação de URL.
fn form_urlencoded(pair: &str) -> String {
    let bytes = pair.replace('+', " ").into_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = std::str::from_utf8(&bytes[at + 1..at + 3]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

fn reply_for(operation: &Value) -> Reply {
    let responses = operation["responses"].as_object().expect("respostas");
    let (status, response) = responses
        .iter()
        .find(|(status, _)| status.starts_with('2'))
        .or_else(|| responses.iter().find(|(status, _)| status.starts_with('3')))
        .expect("resposta de sucesso");
    let status: u16 = status.parse().unwrap();
    if status >= 300 {
        return Reply::new(status, "").header("location", "https://exemplo.invalid/");
    }
    match response["content"]
        .as_object()
        .and_then(|content| content.iter().next())
    {
        None => Reply::new(status, ""),
        Some((mime, media)) if mime == "application/json" => {
            // `null` no cursor: sem próxima página.
            Reply::json(status, samples(&media["schema"], Fill::Full).remove(0))
        }
        Some((mime, _)) => Reply::new(status, "conteúdo").header("content-type", mime),
    }
}
