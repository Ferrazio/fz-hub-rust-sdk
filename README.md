# SDK Rust da Ferrazio

Cliente assíncrono e tipado da [API Ferrazio](https://ferrazio.com): as 2.576 operações
públicas, em 39 módulos, geradas da especificação da API.

- Tipos para requisição e resposta. Dinheiro é `Decimal`, nunca `f64`.
- Repetição automática só quando é segura, com respeito ao `Retry-After`.
- Listas paginadas percorridas sob demanda.
- Erro com classe, código, campos recusados e id da requisição.
- Verificação de webhooks (Ed25519) e rotas de aplicativo OAuth.
- Senhas e tokens não aparecem em `Debug` nem nas mensagens de erro do SDK.

## Instalação

Cada módulo da API é uma feature. Ligue só os que usa: a compilação fica bem menor.

```toml
[dependencies]
fz-hub-rust-sdk = { version = "1", features = ["pay", "webhooks"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Ou pelo terminal: `cargo add fz-hub-rust-sdk --features pay,webhooks`.

Para atualizar, `cargo update -p fz-hub-rust-sdk`. Versões `1.x` não quebram o seu
código: trazem rotas e campos novos e correções. O que mudou está no
[CHANGELOG.md](https://github.com/Ferrazio/fz-hub-rust-sdk/blob/main/CHANGELOG.md).

A feature `full` liga tudo. O TLS padrão é o `rustls`; para usar o do sistema,
desligue as features padrão e ligue `native-tls`. Exige Rust 1.88 ou mais novo.

## Primeiros passos

```rust,no_run
use ferrazio::Ferrazio;

#[tokio::main]
async fn main() -> ferrazio::Result<()> {
    // Lê FERRAZIO_API_KEY. Para passar a chave direto: Ferrazio::new("fz_...")
    let fz = Ferrazio::from_env()?;

    let mut titulos = fz.pay().receivables().list().all();
    while let Some(titulo) = titulos.next().await {
        println!("{}", titulo?.id);
    }
    Ok(())
}
```

O cliente é barato de clonar e pode ser dividido entre tarefas. Crie um só.

## Chamadas

Parâmetros de rota e campos obrigatórios são argumentos; os opcionais são
encadeados. Nada sai antes de `.send().await`.

```rust,no_run
use ferrazio::pay::{CreateReceivableBody, CreateReceivableBodyRequired};
# async fn exemplo(fz: ferrazio::Ferrazio) -> Result<(), Box<dyn std::error::Error>> {
let titulo = CreateReceivableBody::new(CreateReceivableBodyRequired {
    currency: "BRL".into(),
    destination_wallet_id: "123".into(),
    due_date: "2027-01-10".parse()?,
    iam_person_id: "456".into(),
    idempotency_key: "pedido-789".into(),
    original_amount: "199.90".parse()?,
})
.description("Pedido 789");

let criado = fz.pay().receivables().create(&titulo).send().await?;
println!("{}", criado.id);
# Ok(()) }
```

Num `PATCH`, campo que aceita `null` usa `Nullable`: não chamar o método deixa o
campo como está, e passar `Nullable::Null` apaga o valor.

Valor de enum que esta versão ainda não conhece chega como `Unrecognized`, com o
texto recebido, em vez de falhar.

### Ajustes de uma chamada

```rust,no_run
use std::time::Duration;
use ferrazio::RequestOptions;
# async fn exemplo(fz: ferrazio::Ferrazio) -> ferrazio::Result<()> {
let opcoes = RequestOptions::new()
    .organization_id("123")
    .timeout(Duration::from_secs(5));
let pagina = fz.pay().receivables().list().options(opcoes).send().await?;
# let _ = pagina;
# Ok(()) }
```

### Paginação

`.send()` traz uma página, `.pages()` percorre páginas e `.all()` percorre itens.
Os dois últimos implementam `Stream` e também têm `.next()`. Para juntar numa
lista, use `.all().take(100).await?` ou `.all().to_vec().await?`.

### Rota sem método pronto

```rust,no_run
# async fn exemplo(fz: ferrazio::Ferrazio) -> ferrazio::Result<()> {
use ferrazio::Method;
let eu: serde_json::Value = fz.request(Method::GET, "/v1/auth/me").send().await?;
# let _ = eu;
# Ok(()) }
```

## Erros

```rust,no_run
use ferrazio::{ApiErrorKind, Error};
# async fn exemplo(fz: ferrazio::Ferrazio) {
match fz.pay().receivables().get_one("123").send().await {
    Ok(titulo) => println!("{}", titulo.id),
    Err(Error::Api(erro)) => match erro.kind {
        ApiErrorKind::NotFound if erro.unidentified() => println!("credencial inválida"),
        ApiErrorKind::NotFound => println!("título não existe"),
        ApiErrorKind::Validation => {
            for campo in &erro.details {
                println!("{}: {}", campo.field, campo.message);
            }
        }
        _ => println!("{erro} (request_id {:?})", erro.request_id),
    },
    Err(outro) => println!("{outro}"),
}
# }
```

Decida por `kind` ou `code`, nunca pelo texto da mensagem.

## Repetição

Até 2 repetições, com espera crescente:

| Falha | O que repete |
| --- | --- |
| 429 | qualquer método, se a espera pedida for de até 30 s |
| rede, prazo, 502, 503, 504, 520 a 530 | só leitura, ou escrita marcada com `RequestOptions::idempotent(true)` |

Envio em fluxo (`Upload::stream`) nunca é repetido.

## Webhooks

```rust,no_run
use ferrazio::webhooks::{WebhookHeaders, WebhookVerifier};
# async fn exemplo(fz: ferrazio::Ferrazio, corpo: &[u8], cabecalhos: Vec<(String, String)>) -> ferrazio::Result<()> {
// Crie uma vez e reaproveite: guarda as chaves públicas e acompanha a troca delas.
let verificador: WebhookVerifier = fz.webhooks().verifier();

// `corpo` são os bytes exatamente como chegaram.
let cabecalhos: WebhookHeaders = cabecalhos.into_iter().collect();
let evento = verificador.verify(corpo, cabecalhos).await?;
println!("{:?} {:?}", evento.event_type, evento.event_id);
# Ok(()) }
```

`Error::Webhook` é recusa: responda 400. Qualquer outro erro é falha ao buscar as
chaves: responda 5xx, para a entrega ser repetida. Descarte repetidos pelo
`event_id`.

## Aplicativo OAuth

`fz.oauth_app()` troca, renova e revoga tokens. Para o cliente renovar sozinho
quando o token expira, implemente `AccessTokenProvider` e passe em
`Ferrazio::builder().access_token(...)`. A renovação é uma só, mesmo com várias
chamadas simultâneas.

## Configuração

| Método do `builder` | Variável | Padrão |
| --- | --- | --- |
| `api_key` | `FERRAZIO_API_KEY` | |
| `token` | `FERRAZIO_TOKEN` | |
| `organization_id` | `FERRAZIO_ORGANIZATION_ID` | a da credencial |
| `base_url` | `FERRAZIO_BASE_URL` | `https://gate.ferrazio.com` |
| `timeout` | | 30 s por tentativa |
| `max_retries` | | 2 |
| `max_retry_after` | | 30 s |

As variáveis só são lidas por `Ferrazio::from_env()` ou `.env()` no `builder`.

## Segurança

Veja [SECURITY.md](https://github.com/Ferrazio/fz-hub-rust-sdk/blob/main/SECURITY.md).
