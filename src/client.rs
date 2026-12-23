//! Cliente, configuração e credenciais.

use std::fmt;
use std::future::Future;
use std::net::Ipv4Addr;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, Url};
use tokio::sync::Mutex;

use crate::call::Call;
use crate::error::{BoxError, Error, Result};

/// Endereço da API em produção.
pub const DEFAULT_BASE_URL: &str = "https://gate.ferrazio.com";

/// Versão deste SDK, enviada no `User-Agent`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Futuro em caixa, usado por [`AccessTokenProvider`].
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// De onde vem o token de um aplicativo OAuth.
///
/// Deixe a renovação junto de onde o refresh token está guardado (por exemplo,
/// com uma trava por instalação); o cliente só pede.
pub trait AccessTokenProvider: Send + Sync {
    /// Token de acesso atual.
    fn access_token(&self) -> BoxFuture<'_, Result<String, BoxError>>;

    /// Renova depois que a API recusou `rejected` por expiração e devolve o
    /// token novo. Quem devolve `Ok(None)` (o padrão) recebe o erro
    /// `token_expired` como veio.
    fn refresh<'a>(&'a self, rejected: &'a str) -> BoxFuture<'a, Result<Option<String>, BoxError>> {
        let _ = rejected;
        Box::pin(async { Ok(None) })
    }
}

/// Provedor mais a última renovação, dividida entre chamadas simultâneas.
pub(crate) struct Renewer {
    provider: Arc<dyn AccessTokenProvider>,
    /// Token recusado e o que entrou no lugar dele.
    last: Mutex<Option<(String, String)>>,
}

impl Renewer {
    pub(crate) async fn current(&self) -> Result<String> {
        self.provider
            .access_token()
            .await
            .map_err(Error::AccessToken)
    }

    /// Uma renovação por vez: quem chega com o mesmo token recusado aproveita o novo.
    pub(crate) async fn renew(&self, rejected: &str) -> Result<Option<String>> {
        let mut last = self.last.lock().await;
        if let Some((old, new)) = &*last
            && old == rejected
        {
            return Ok(Some(new.clone()));
        }
        let renewed = self
            .provider
            .refresh(rejected)
            .await
            .map_err(Error::AccessToken)?;
        if let Some(new) = &renewed {
            *last = Some((rejected.to_owned(), new.clone()));
        }
        Ok(renewed)
    }
}

#[derive(Clone)]
pub(crate) struct Config {
    pub(crate) base_url: String,
    pub(crate) access: Option<Arc<Renewer>>,
    pub(crate) token: Option<HeaderValue>,
    pub(crate) api_key: Option<HeaderValue>,
    pub(crate) organization_id: Option<HeaderValue>,
    /// Zero desliga o prazo.
    pub(crate) timeout: Duration,
    pub(crate) max_retries: u32,
    pub(crate) max_retry_after: Duration,
    /// Já com `Accept` e `User-Agent`.
    pub(crate) headers: HeaderMap,
    pub(crate) http: reqwest::Client,
}

/// Cliente da API Ferrazio.
///
/// Clonar é barato: os clones dividem as conexões e a configuração. Crie um só e
/// passe adiante.
///
/// ```no_run
/// # async fn exemplo() -> ferrazio::Result<()> {
/// let fz = ferrazio::Ferrazio::new("fz_...")?;
/// let eu: serde_json::Value = fz.request(ferrazio::Method::GET, "/v1/auth/me").send().await?;
/// # Ok(()) }
/// ```
#[derive(Clone)]
pub struct Ferrazio {
    pub(crate) config: Arc<Config>,
}

impl fmt::Debug for Ferrazio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ferrazio")
            .field("base_url", &self.config.base_url)
            .field("organization_id", &self.config.organization_id)
            .finish_non_exhaustive()
    }
}

impl Ferrazio {
    /// Cliente de produção com uma chave de API (`fz_...`). Não lê variáveis de ambiente.
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    /// Cliente configurado pelas variáveis `FERRAZIO_API_KEY`, `FERRAZIO_TOKEN`,
    /// `FERRAZIO_ORGANIZATION_ID` e `FERRAZIO_BASE_URL`.
    pub fn from_env() -> Result<Self> {
        Self::builder().env().build()
    }

    /// Começa uma configuração.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Endereço da API com que este cliente fala.
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Outro cliente igual a este, rodando em outra organização.
    pub fn with_organization(&self, organization_id: impl AsRef<str>) -> Result<Self> {
        let id = header_value("id da organização", organization_id.as_ref(), false)?;
        Ok(self.derive(|config| config.organization_id = Some(id)))
    }

    /// Outro cliente igual a este, autenticado só por este token de sessão.
    pub fn with_token(&self, token: impl AsRef<str>) -> Result<Self> {
        let token = header_value("token", &format!("Bearer {}", token.as_ref()), true)?;
        Ok(self.derive(|config| {
            config.access = None;
            config.api_key = None;
            config.token = Some(token);
        }))
    }

    /// Outro cliente igual a este, sem nenhuma credencial.
    pub fn without_credentials(&self) -> Self {
        self.derive(|config| {
            config.access = None;
            config.token = None;
            config.api_key = None;
        })
    }

    fn derive(&self, change: impl FnOnce(&mut Config)) -> Self {
        let mut config = (*self.config).clone();
        change(&mut config);
        Ferrazio {
            config: Arc::new(config),
        }
    }

    /// Chama qualquer rota da API, com a mesma autenticação, repetição e
    /// tratamento de erro dos métodos prontos. `path` começa com `/` e já vem
    /// com os parâmetros codificados.
    pub fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        path: impl Into<String>,
    ) -> Call<T> {
        Call::custom(self, method, path.into())
    }

    /// Verificação dos webhooks que a plataforma manda para você.
    #[cfg(feature = "webhooks")]
    pub fn webhooks(&self) -> crate::webhooks::Webhooks {
        crate::webhooks::Webhooks::new(self.clone())
    }

    /// Rotas de aplicativo OAuth: troca, renovação e revogação de token.
    pub fn oauth_app(&self) -> crate::oauth_app::OAuthApp {
        crate::oauth_app::OAuthApp::new(self.clone())
    }
}

/// Configuração de um [`Ferrazio`].
#[derive(Default)]
#[must_use]
pub struct ClientBuilder {
    api_key: Option<String>,
    token: Option<String>,
    access: Option<Arc<dyn AccessTokenProvider>>,
    organization_id: Option<String>,
    base_url: Option<String>,
    allow_insecure_http: bool,
    timeout: Option<Duration>,
    max_retries: Option<u32>,
    max_retry_after: Option<Duration>,
    headers: Vec<(String, String)>,
    user_agent: Option<String>,
    http: Option<reqwest::Client>,
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("base_url", &self.base_url)
            .field("organization_id", &self.organization_id)
            .finish_non_exhaustive()
    }
}

impl ClientBuilder {
    /// Chave de API (`fz_...`).
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Token de sessão. Vale mais que a chave de API.
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Credencial de aplicativo OAuth. Vale mais que o token de sessão e a chave de API.
    pub fn access_token(mut self, provider: impl AccessTokenProvider + 'static) -> Self {
        self.access = Some(Arc::new(provider));
        self
    }

    /// Organização em que as chamadas rodam. Sem ela, vale a organização da credencial.
    pub fn organization_id(mut self, organization_id: impl Into<String>) -> Self {
        self.organization_id = Some(organization_id.into());
        self
    }

    /// Endereço da API. Precisa ser `https`; `http` só em endereço local ou de
    /// rede privada, ou com [`allow_insecure_http`](Self::allow_insecure_http).
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Aceita `http` em qualquer endereço. A credencial viaja em texto claro:
    /// use só numa rede em que você confia.
    pub fn allow_insecure_http(mut self, allow: bool) -> Self {
        self.allow_insecure_http = allow;
        self
    }

    /// Prazo de cada tentativa, até o fim da resposta. Padrão: 30 s. Zero desliga.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Quantas vezes repetir uma chamada que falhou. Padrão: 2.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = Some(max_retries);
        self
    }

    /// Maior espera pedida pela API (`Retry-After`) que o cliente aceita. Acima
    /// disso, o erro sai na hora. Padrão: 30 s.
    pub fn max_retry_after(mut self, max_retry_after: Duration) -> Self {
        self.max_retry_after = Some(max_retry_after);
        self
    }

    /// Cabeçalho enviado em toda chamada.
    pub fn default_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Troca o `User-Agent` padrão.
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Usa o seu `reqwest::Client` (proxy, certificados, limites). Desligue nele
    /// o redirecionamento automático (`redirect::Policy::none()`), como faz o
    /// cliente padrão.
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    /// Preenche o que ainda não foi informado com as variáveis `FERRAZIO_*`.
    /// Variável vazia conta como ausente.
    pub fn env(mut self) -> Self {
        let read = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        self.api_key = self.api_key.or_else(|| read("FERRAZIO_API_KEY"));
        self.token = self.token.or_else(|| read("FERRAZIO_TOKEN"));
        self.organization_id = self
            .organization_id
            .or_else(|| read("FERRAZIO_ORGANIZATION_ID"));
        self.base_url = self.base_url.or_else(|| read("FERRAZIO_BASE_URL"));
        self
    }

    /// Confere a configuração e cria o cliente.
    pub fn build(self) -> Result<Ferrazio> {
        let base_url = safe_base_url(
            self.base_url.as_deref().unwrap_or(DEFAULT_BASE_URL),
            self.allow_insecure_http,
        )?;
        let mut headers = HeaderMap::new();
        headers.insert("accept", HeaderValue::from_static("application/json"));
        let agent = self
            .user_agent
            .unwrap_or_else(|| format!("ferrazio-sdk-rust/{VERSION}"));
        headers.insert("user-agent", header_value("user-agent", &agent, false)?);
        for (name, value) in &self.headers {
            headers.insert(header_name(name)?, header_value(name, value, true)?);
        }
        let http = match self.http {
            Some(http) => http,
            None => reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|error| {
                    Error::Config(format!("não foi possível criar o cliente HTTP: {error}"))
                })?,
        };
        let credential = |scheme: &str, value: Option<String>| {
            value
                .filter(|value| !value.is_empty())
                .map(|value| header_value("credencial", &format!("{scheme} {value}"), true))
                .transpose()
        };
        Ok(Ferrazio {
            config: Arc::new(Config {
                base_url,
                access: self.access.map(|provider| {
                    Arc::new(Renewer {
                        provider,
                        last: Mutex::new(None),
                    })
                }),
                token: credential("Bearer", self.token)?,
                api_key: credential("ApiKey", self.api_key)?,
                organization_id: self
                    .organization_id
                    .filter(|id| !id.is_empty())
                    .map(|id| header_value("id da organização", &id, false))
                    .transpose()?,
                timeout: self.timeout.unwrap_or(Duration::from_secs(30)),
                max_retries: self.max_retries.unwrap_or(2),
                max_retry_after: self.max_retry_after.unwrap_or(Duration::from_secs(30)),
                headers,
                http,
            }),
        })
    }
}

pub(crate) fn header_name(name: &str) -> Result<HeaderName> {
    HeaderName::from_bytes(name.as_bytes())
        .map_err(|_| Error::Config(format!("nome de cabeçalho inválido: {name:?}")))
}

/// O valor nunca entra na mensagem de erro: pode ser uma credencial.
pub(crate) fn header_value(what: &str, value: &str, sensitive: bool) -> Result<HeaderValue> {
    let mut header = HeaderValue::from_bytes(value.as_bytes())
        .map_err(|_| Error::Config(format!("{what}: o valor tem caractere inválido")))?;
    header.set_sensitive(sensitive);
    Ok(header)
}

/// Recusa endereço que mandaria credencial em texto claro por uma rede que não é sua.
fn safe_base_url(text: &str, allow_insecure_http: bool) -> Result<String> {
    let url = Url::parse(text).ok().filter(Url::has_host).ok_or_else(|| {
        Error::Config("endereço da API inválido: use um endereço https completo".into())
    })?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err(Error::Config(
            "endereço da API inválido: não use usuário e senha no endereço".into(),
        ));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(Error::Config(
            "endereço da API inválido: não use query nem fragmento".into(),
        ));
    }
    match url.scheme() {
        "https" => {}
        "http" if allow_insecure_http || is_local(url.host_str().unwrap_or_default()) => {}
        "http" => {
            return Err(Error::Config(format!(
                "endereço http recusado ({}): a credencial viajaria em texto claro. Use https, ou \
                 allow_insecure_http numa rede em que você confia",
                url.host_str().unwrap_or_default()
            )));
        }
        _ => {
            return Err(Error::Config(
                "endereço da API inválido: só https é aceito".into(),
            ));
        }
    }
    Ok(url.as_str().trim_end_matches('/').to_owned())
}

fn is_local(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host == "[::1]"
        || host
            .parse::<Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback() || ip.is_private())
}
