//! Núcleo: credencial, rota, repetição, erros, prazo e paginação.

#[allow(dead_code)]
mod harness;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use ferrazio::{
    AccessTokenProvider, ApiErrorKind, BoxError, BoxFuture, Error, Ferrazio, Method, RequestOptions,
};
use harness::{Reply, Server};
use serde_json::{Value, json};

fn ok() -> Reply {
    Reply::json(200, json!({"ok": true}))
}

async fn get(fz: &Ferrazio) -> ferrazio::Result<Value> {
    fz.request(Method::GET, "/v1/x").send().await
}

fn builder(server: &Server) -> ferrazio::ClientBuilder {
    Ferrazio::builder().base_url(&server.url)
}

#[tokio::test]
async fn credencial_e_precedencia() {
    let server = Server::replies([ok()]).await;
    get(&server.client()).await.unwrap();
    let both = builder(&server)
        .api_key("fz_a")
        .token("sessao")
        .build()
        .unwrap();
    get(&both).await.unwrap();
    get(&both.without_credentials()).await.unwrap();
    get(&both.with_token("outro").unwrap()).await.unwrap();
    both.request::<Value>(Method::GET, "/v1/x")
        .options(RequestOptions::new().header("Authorization", "Basic abc"))
        .send()
        .await
        .unwrap();
    let sent: Vec<_> = server
        .received()
        .iter()
        .map(|request| request.header("authorization").map(str::to_owned))
        .collect();
    let text = |value: &str| Some(value.to_owned());
    assert_eq!(
        sent,
        [
            text("ApiKey fz_teste"),
            text("Bearer sessao"),
            None,
            text("Bearer outro"),
            text("Basic abc")
        ]
    );
    let first = &server.received()[0];
    assert_eq!(first.header("accept"), Some("application/json"));
    assert_eq!(
        first.header("user-agent"),
        Some(concat!("ferrazio-sdk-rust/", env!("CARGO_PKG_VERSION")))
    );
}

#[tokio::test]
async fn organizacao_do_cliente_do_derivado_e_da_chamada() {
    let server = Server::replies([ok()]).await;
    let fz = builder(&server).organization_id("1").build().unwrap();
    get(&fz).await.unwrap();
    get(&fz.with_organization("2").unwrap()).await.unwrap();
    fz.request::<Value>(Method::GET, "/v1/x")
        .options(RequestOptions::new().organization_id("3"))
        .send()
        .await
        .unwrap();
    let sent: Vec<_> = server
        .received()
        .iter()
        .map(|request| request.header("x-organization-id").unwrap().to_owned())
        .collect();
    assert_eq!(sent, ["1", "2", "3"]);
}

#[test]
fn endereco_da_api() {
    let build = |url: &str| Ferrazio::builder().base_url(url).build();
    for good in [
        "https://gate.exemplo.com",
        "http://localhost:8080",
        "http://api.localhost",
        "http://127.0.0.1:1",
        "http://[::1]:1",
        "http://10.0.0.1",
        "http://172.16.0.1",
        "http://192.168.0.10",
    ] {
        assert!(build(good).is_ok(), "{good}");
    }
    for bad in [
        "http://gate.exemplo.com",
        "http://172.32.0.1",
        "http://10.exemplo.com",
        concat!("https://u:", "s3gr3do@gate.exemplo.com"),
        "https://gate.exemplo.com?a=1",
        "ftp://localhost",
        "gate.exemplo.com",
        "",
    ] {
        let error = build(bad).expect_err(bad);
        assert!(matches!(error, Error::Config(_)));
        assert!(!error.to_string().contains("s3gr3do"));
    }
    let trimmed = build("https://gate.exemplo.com/base//").unwrap();
    assert_eq!(trimmed.base_url(), "https://gate.exemplo.com/base");
    let forced = Ferrazio::builder()
        .base_url("http://gate.exemplo.com")
        .allow_insecure_http(true)
        .build();
    assert!(forced.is_ok());
}

#[test]
fn segredo_nao_aparece_em_debug_nem_em_erro() {
    let builder = Ferrazio::builder().api_key("fz_s3gr3do").token("s3gr3do");
    assert!(!format!("{builder:?}").contains("s3gr3do"));
    assert!(!format!("{:?}", builder.build().unwrap()).contains("s3gr3do"));
    let error = Ferrazio::new("s3gr3do\n").unwrap_err();
    assert!(!format!("{error:?} {error}").contains("s3gr3do"));
    let options = RequestOptions::new().header("authorization", "s3gr3do");
    assert!(!format!("{options:?}").contains("s3gr3do"));
}

#[tokio::test]
async fn query_corpo_e_rota_livre() {
    let server = Server::replies([ok()]).await;
    let fz = server.client();
    fz.request::<Value>(Method::POST, "/v1/x")
        .query("a", "é &1")
        .query("a", 2)
        .body(&json!({"n": 1}))
        .send()
        .await
        .unwrap();
    let request = &server.received()[0];
    assert_eq!(request.query, ["a=%C3%A9+%261", "a=2"]);
    assert_eq!(request.json(), json!({"n": 1}));
    assert_eq!(request.header("content-type"), Some("application/json"));
    for bad in ["v1/x", "/v1/x?a=1", "/v1/x#a"] {
        let error = fz
            .request::<Value>(Method::GET, bad)
            .send()
            .await
            .unwrap_err();
        assert!(matches!(error, Error::InvalidRequest(_)));
    }
    assert_eq!(server.received().len(), 1);
}

#[tokio::test]
async fn erro_canonico_e_forma_curta() {
    let server = Server::replies([
        Reply::json(
            422,
            json!({"error": "validation", "code": "email_invalido", "message": "Confira os campos",
                   "request_id": "r1", "details": [{"field": "email", "message": "inválido"}]}),
        ),
        Reply::json(409, json!({"error": "Já existe"})).header("x-request-id", "r2"),
        Reply::new(404, ""),
        Reply::new(400, "<html>"),
    ])
    .await;
    let fz = server.client();
    let error = get(&fz).await.unwrap_err();
    let api = error.api().unwrap();
    assert_eq!(
        (api.kind, api.code.as_str()),
        (ApiErrorKind::Validation, "email_invalido")
    );
    assert_eq!(api.details[0].field, "email");
    assert_eq!(
        error.to_string(),
        "GET /v1/x falhou com 422: Confira os campos [email_invalido] (request_id r1)"
    );
    let error = get(&fz).await.unwrap_err();
    let api = error.api().unwrap();
    assert_eq!(
        (api.error.as_str(), api.code.as_str()),
        ("conflict", "conflict")
    );
    assert_eq!(api.message.as_deref(), Some("Já existe"));
    assert_eq!(api.request_id.as_deref(), Some("r2"));
    let error = get(&fz).await.unwrap_err();
    assert!(error.is_not_found() && error.api().unwrap().unidentified());
    let error = get(&fz).await.unwrap_err();
    assert_eq!(error.api().unwrap().body, Some(json!("<html>")));
}

#[tokio::test]
async fn resposta_fora_do_formato_nao_vaza_o_conteudo() {
    let server = Server::replies([Reply::json(200, json!("s3gr3do")), Reply::new(200, "")]).await;
    let fz = server.client();
    let call = || fz.request::<Vec<i32>>(Method::GET, "/v1/x").send();
    let error = call().await.unwrap_err();
    assert!(matches!(error, Error::Decode { status: 200, .. }));
    assert!(!error.to_string().contains("s3gr3do"), "{error}");
    assert!(matches!(call().await.unwrap_err(), Error::Decode { .. }));
}

#[tokio::test]
async fn limite_de_chamadas_repete_ate_em_post() {
    let server = Server::replies([Reply::new(429, "").header("retry-after", "0"), ok()]).await;
    let fz = server.client();
    fz.request::<Value>(Method::POST, "/v1/x")
        .send()
        .await
        .unwrap();
    assert_eq!(server.received().len(), 2);
}

#[tokio::test]
async fn espera_longa_vira_erro_na_hora() {
    let server = Server::replies([Reply::new(429, "").header("retry-after", "120")]).await;
    let error = get(&server.client()).await.unwrap_err();
    assert_eq!(error.kind(), Some(ApiErrorKind::RateLimit));
    assert_eq!(
        error.api().unwrap().retry_after,
        Some(Duration::from_secs(120))
    );
    assert_eq!(server.received().len(), 1);
}

#[tokio::test]
async fn falha_da_plataforma_so_repete_quando_e_seguro() {
    for status in [502, 503, 504, 520, 530] {
        let cases = [
            (Method::GET, false, 2),
            (Method::POST, false, 1),
            (Method::PUT, false, 1),
            (Method::DELETE, false, 1),
            (Method::POST, true, 2),
        ];
        for (method, idempotent, expected) in cases {
            let server =
                Server::replies([Reply::new(status, "").header("retry-after", "0"), ok()]).await;
            let _ = server
                .client()
                .request::<Value>(method.clone(), "/v1/x")
                .options(RequestOptions::new().idempotent(idempotent))
                .send()
                .await;
            assert_eq!(
                server.received().len(),
                expected,
                "{method} {status} {idempotent}"
            );
        }
    }
    let server = Server::replies([Reply::new(500, "")]).await;
    assert_eq!(get(&server.client()).await.unwrap_err().status(), Some(500));
    assert_eq!(server.received().len(), 1);
}

#[tokio::test]
async fn desiste_depois_do_limite_de_repeticoes() {
    let server = Server::replies([Reply::new(503, "").header("retry-after", "0")]).await;
    let fz = builder(&server).max_retries(3).build().unwrap();
    assert_eq!(get(&fz).await.unwrap_err().status(), Some(503));
    assert_eq!(server.take().len(), 4);
    let none = RequestOptions::new().max_retries(0);
    let call = fz.request::<Value>(Method::GET, "/v1/x").options(none);
    assert!(call.send().await.is_err());
    assert_eq!(server.received().len(), 1);
}

#[tokio::test]
async fn prazo_e_conexao_perdida() {
    let server = Server::replies([ok().delay(5_000)]).await;
    let start = Instant::now();
    let short = RequestOptions::new()
        .timeout(Duration::from_millis(50))
        .max_retries(0);
    let error = server
        .client()
        .request::<Value>(Method::GET, "/v1/x")
        .options(short)
        .send()
        .await
        .unwrap_err();
    assert!(error.is_timeout() && start.elapsed() < Duration::from_secs(3));

    let server = Server::replies([Reply::hang_up()]).await;
    let error = server
        .client()
        .request::<Value>(Method::POST, "/v1/x")
        .query("cpf", "s3gr3do")
        .send()
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Connection { .. }));
    assert!(!format!("{error} {error:?}").contains("s3gr3do"));
}

#[tokio::test]
async fn corpo_cortado_repete_em_leitura() {
    let cut = Reply::new(200, "{").header("content-length", "50");
    let server = Server::replies([cut, ok()]).await;
    get(&server.client()).await.unwrap();
    assert_eq!(server.received().len(), 2);
}

#[tokio::test]
async fn redirecionamento_nao_e_seguido() {
    let server = Server::replies([Reply::new(302, "").header("location", "/v1/outro")]).await;
    let raw = server
        .client()
        .request::<Value>(Method::GET, "/v1/x")
        .send_raw()
        .await
        .unwrap();
    assert_eq!(
        (raw.status().as_u16(), raw.location()),
        (302, Some("/v1/outro"))
    );
    assert_eq!(server.received().len(), 1);
}

// ------------------------------------------------------------------ token de aplicativo

struct Provider {
    renewals: Arc<AtomicUsize>,
    gives: Option<&'static str>,
}

impl AccessTokenProvider for Provider {
    fn access_token(&self) -> BoxFuture<'_, Result<String, BoxError>> {
        Box::pin(async { Ok("velho".to_owned()) })
    }

    fn refresh<'a>(&'a self, rejected: &'a str) -> BoxFuture<'a, Result<Option<String>, BoxError>> {
        Box::pin(async move {
            assert_eq!(rejected, "velho");
            self.renewals.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(30)).await;
            Ok(self.gives.map(str::to_owned))
        })
    }
}

fn expired() -> Reply {
    Reply::json(
        401,
        json!({"error": "unauthenticated", "code": "token_expired", "message": "x"}),
    )
}

async fn token_server(accepted: &'static str) -> Server {
    Server::start(move |request| match request.header("authorization") {
        Some(sent) if sent == format!("Bearer {accepted}") => ok(),
        _ => expired(),
    })
    .await
}

#[tokio::test]
async fn renovacao_unica_dividida_entre_chamadas() {
    let server = token_server("novo").await;
    let renewals = Arc::new(AtomicUsize::new(0));
    let provider = Provider {
        renewals: renewals.clone(),
        gives: Some("novo"),
    };
    let fz = builder(&server)
        .api_key("fz_a")
        .access_token(provider)
        .max_retries(0)
        .build()
        .unwrap();
    let other = fz.with_organization("9").unwrap();
    let (a, b, c) = tokio::join!(get(&fz), get(&fz), get(&other));
    assert!(a.is_ok() && b.is_ok() && c.is_ok());
    assert_eq!(renewals.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn segundo_token_expirado_ou_sem_renovacao_vira_erro() {
    for (gives, calls) in [(Some("tambem_velho"), 2), (None, 1)] {
        let server = token_server("nenhum").await;
        let provider = Provider {
            renewals: Arc::default(),
            gives,
        };
        let fz = builder(&server).access_token(provider).build().unwrap();
        assert_eq!(
            get(&fz).await.unwrap_err().kind(),
            Some(ApiErrorKind::TokenExpired)
        );
        assert_eq!(server.received().len(), calls);
    }
}

#[tokio::test]
async fn authorization_da_chamada_desliga_o_provedor() {
    let server = Server::replies([expired()]).await;
    let renewals = Arc::new(AtomicUsize::new(0));
    let provider = Provider {
        renewals: renewals.clone(),
        gives: Some("novo"),
    };
    let fz = builder(&server).access_token(provider).build().unwrap();
    let options = RequestOptions::new().header("authorization", "Bearer meu");
    let call = fz.request::<Value>(Method::GET, "/v1/x").options(options);
    assert!(call.send().await.is_err());
    assert_eq!(
        server.received()[0].header("authorization"),
        Some("Bearer meu")
    );
    assert_eq!(renewals.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn oauth_troca_renova_e_revoga() {
    let tokens = json!({"access_token": "a", "token_type": "Bearer", "expires_in": 900,
        "refresh_token": "r", "scope": "pay:read", "installation_id": "1", "tenant_id": "2",
        "organization_id": "3"});
    let server = Server::replies([
        Reply::json(200, tokens.clone()),
        Reply::json(200, tokens),
        Reply::new(200, ""),
    ])
    .await;
    let oauth = server.client().oauth_app();
    let app = ferrazio::oauth_app::OAuthClient::new("id:1", "s3gr3do");
    assert!(!format!("{app:?}").contains("s3gr3do"));
    let pair = oauth
        .exchange_code(&app, "c", "https://loja/volta", "v")
        .await
        .unwrap();
    assert_eq!(pair.access_token.expose(), "a");
    oauth.refresh(&app, "r", None).await.unwrap();
    oauth.revoke(&app, "r").await.unwrap();
    let received = server.received();
    // "id%3A1:s3gr3do"
    assert_eq!(
        received[0].header("authorization"),
        Some("Basic aWQlM0ExOnMzZ3IzZG8=")
    );
    assert_eq!(
        received[0].header("content-type"),
        Some("application/x-www-form-urlencoded")
    );
    let mut fields: Vec<_> = received[0].text().split('&').map(str::to_owned).collect();
    fields.sort();
    assert_eq!(
        fields,
        [
            "code=c",
            "code_verifier=v",
            "grant_type=authorization_code",
            "redirect_uri=https%3A%2F%2Floja%2Fvolta"
        ]
    );
    assert!(!received[1].text().contains("scope"));
    assert_eq!(
        (received[2].path.as_str(), received[2].text().as_str()),
        ("/v1/oauth/revoke", "token=r")
    );
}

// ------------------------------------------------------------------ com módulos

#[cfg(feature = "pay")]
mod pay {
    use super::*;
    use ferrazio::pay::ReceivablesListDto;

    fn page(ids: &[&str], next: &str) -> Reply {
        let mut page =
            serde_json::to_value(harness::sample::<ReceivablesListDto>("ReceivablesListDto"))
                .unwrap();
        let item = page["items"][0].clone();
        page["items"] = ids
            .iter()
            .map(|id| {
                let mut item = item.clone();
                item["id"] = json!(id);
                item
            })
            .collect();
        page["next_page_token"] = json!(next);
        Reply::json(200, page)
    }

    #[tokio::test]
    async fn percorre_paginas_mantendo_os_filtros() {
        let server = Server::replies([page(&["1", "2"], "B"), page(&["3"], "")]).await;
        let items = server
            .client()
            .pay()
            .receivables()
            .list()
            .organization_id("9")
            .all()
            .to_vec()
            .await
            .unwrap();
        assert_eq!(
            items
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["1", "2", "3"]
        );
        let received = server.received();
        assert_eq!(received[0].query, ["organization_id=9"]);
        assert_eq!(received[1].query, ["organization_id=9", "page_token=B"]);
    }

    #[tokio::test]
    async fn listas_sao_stream() {
        use futures_util::TryStreamExt;
        let server = Server::replies([page(&["1", "2"], "B"), page(&["3"], "")]).await;
        let list = || server.client().pay().receivables().list();
        let pages: Vec<_> = list().pages().try_collect().await.unwrap();
        assert_eq!(pages.len(), 2);
    }

    #[tokio::test]
    async fn limite_nao_busca_pagina_a_mais() {
        let server = Server::replies([page(&["1", "2"], "B")]).await;
        let list = || server.client().pay().receivables().list();
        assert_eq!(list().all().take(2).await.unwrap().len(), 2);
        assert_eq!(server.take().len(), 1);
        assert!(list().all().take(0).await.unwrap().is_empty());
        assert!(server.received().is_empty());
    }

    #[tokio::test]
    async fn cursor_repetido_encerra() {
        let server =
            Server::replies([page(&["1"], "A"), page(&["2"], "B"), page(&["3"], "A")]).await;
        let items = server
            .client()
            .pay()
            .receivables()
            .list()
            .all()
            .to_vec()
            .await
            .unwrap();
        assert_eq!((items.len(), server.received().len()), (3, 3));
    }

    #[tokio::test]
    async fn erro_no_meio_sai_uma_vez_e_encerra() {
        let server = Server::replies([page(&["1"], "B"), Reply::new(500, "")]).await;
        let mut items = server.client().pay().receivables().list().all();
        assert!(items.next().await.unwrap().is_ok());
        assert!(items.next().await.unwrap().is_err());
        assert!(items.next().await.is_none());
    }

    #[tokio::test]
    async fn parametro_de_rota_e_codificado_ou_recusado() {
        let server = Server::replies([ok()]).await;
        let fz = server.client();
        let _ = fz.pay().receivables().get_one("a/b?c d").send().await;
        assert_eq!(server.take()[0].path, "/v1/pay/receivables/a%2Fb%3Fc%20d");
        for bad in ["", ".", "..", "%2e%2E", ".%2e"] {
            let error = fz
                .pay()
                .receivables()
                .get_one(bad)
                .send()
                .await
                .unwrap_err();
            assert!(matches!(error, Error::InvalidRequest(_)), "{bad:?}");
        }
        assert!(server.received().is_empty());
    }
}
