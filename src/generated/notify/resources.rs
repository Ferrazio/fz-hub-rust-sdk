//! Rotas do módulo `notify`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    BadgeDto, MutationResultDto, PreferencesDto, RegisterPushDeviceBody, SetPreferenceBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `notify`. Acesso: `fz.notify()`.
#[derive(Debug, Clone)]
pub struct Notify(pub(crate) Ferrazio);

impl Notify {
    /// Arquiva (soft-delete) um item do inbox.
    ///
    /// Tira o item do inbox sem apagá-lo: é remoção lógica, e o histórico continua
    /// para auditoria e para a retenção decidir depois.
    ///
    /// Também devolve o badge atualizado.
    ///
    /// - `id`: Id do item
    ///
    /// Rota: `POST /v1/notify/items/{id}/archive`
    #[inline]
    pub fn archive_item(&self, id: &str) -> Call<MutationResultDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/notify/items/{id}/archive",
            &[&id],
        )
    }

    /// Contador do usuário corrente - **fallback** de quem não tem requisição em
    /// que pegar carona (o caminho normal é o header `X-Fz-Notify-*`).
    ///
    /// Contador de não lidos do próprio usuário. É o **fallback**: o caminho normal é
    /// o contador pegar carona nos headers `X-Fz-Notify-*` de qualquer resposta
    /// autenticada, sem custar uma requisição a mais.
    ///
    /// Existe para quem está numa tela que só lê e não faz chamada nenhuma. Não há
    /// WebSocket por decisão de produto, então o par header mais tique de fallback é
    /// todo o mecanismo de atualização.
    ///
    /// Rota: `GET /v1/notify/badge`
    #[inline]
    pub fn get_badge(&self) -> Call<BadgeDto> {
        Call::json(&self.0, Method::GET, "/v1/notify/badge", &[])
    }

    /// `GET /v1/notify/ping` - o tique de fallback T3.
    ///
    /// # Por que uma rota que não faz nada é a implementação certa
    ///
    /// Quem cobre o buraco real: o usuário que está **lendo** a tela sem clicar.
    /// Quem age gera requisição o tempo todo, e cada uma já traz o badge de volta -
    /// o timer do front é resetado por qualquer resposta com os headers, então esse
    /// usuário nunca chega a disparar um tique.
    ///
    /// # O semáforo do front NÃO é o controle de abuso
    ///
    /// Ele vive no cliente e um script adulterado o ignora. Nunca troque um pelo outro.
    /// Preferências de silenciamento do usuário corrente.
    ///
    /// Rota: `GET /v1/notify/preferences`
    #[inline]
    pub fn get_preferences(&self) -> Call<PreferencesDto> {
        Call::json(&self.0, Method::GET, "/v1/notify/preferences", &[])
    }

    /// Preferências de push por tipo do usuário corrente. Mesmo formato e mesmo
    /// opt-out das do sininho; silenciar o tipo no sininho já silencia o push.
    ///
    /// Lista, por tipo de evento, se o push está ligado para a pessoa da sessão.
    ///
    /// Rota: `GET /v1/notify/push-preferences`
    #[inline]
    pub fn get_push_preferences(&self) -> Call<PreferencesDto> {
        Call::json(&self.0, Method::GET, "/v1/notify/push-preferences", &[])
    }

    /// Lista o inbox do usuário corrente (keyset + janela visível de 7 dias).
    ///
    /// Devolve os itens do próprio usuário, paginados por cursor opaco, dentro de uma
    /// janela visível de 7 dias. A janela é do produto, não do armazenamento: itens
    /// mais velhos continuam no banco até a retenção apagá-los, mas não aparecem aqui
    /// nem contam no badge.
    ///
    /// O comunicado do operador não é replicado por usuário: ele existe como uma linha
    /// só e é combinado na leitura com a marca-d'água de cada pessoa. Para o cliente
    /// isso é invisível, e é o que impede um aviso para todos de virar milhões de
    /// linhas.
    ///
    /// Rota: `GET /v1/notify/inbox`
    #[inline]
    pub fn list_inbox(&self) -> ops::ListInbox {
        ops::ListInbox(Call::json(&self.0, Method::GET, "/v1/notify/inbox", &[]))
    }

    /// `POST /v1/notify/read-all`: marca como **lidos** todos os itens do usuário.
    ///
    /// É o botão "Marcar todas como lidas" do painel. Diferente do `seen`, tira o
    /// destaque de cada item. Comunicado não entra: não tem leitura por item.
    ///
    /// Rota: `POST /v1/notify/read-all`
    #[inline]
    pub fn mark_all_read(&self) -> Call<BadgeDto> {
        Call::json(&self.0, Method::POST, "/v1/notify/read-all", &[])
    }

    /// `POST /v1/notify/seen` - marca tudo como **visto** (zera o badge).
    ///
    /// `seen` ≠ `read`. Abrir o painel zera o
    /// contador; os itens continuam destacados como novos até serem abertos um a
    /// um. Sem essa separação, ou o badge teima depois de a pessoa já ter olhado,
    /// ou a lista perde o destaque do que ainda não foi lido.
    ///
    /// Rota: `POST /v1/notify/seen`
    #[inline]
    pub fn mark_all_seen(&self) -> Call<BadgeDto> {
        Call::json(&self.0, Method::POST, "/v1/notify/seen", &[])
    }

    /// Marca um item como lido.
    ///
    /// Marca o item como lido e devolve o badge já atualizado, para a tela não precisar
    /// de uma segunda chamada só para descobrir o novo contador.
    ///
    /// Só atinge item do próprio usuário: item de outra pessoa é indistinguível de item
    /// inexistente.
    ///
    /// - `id`: Id do item
    ///
    /// Rota: `POST /v1/notify/items/{id}/read`
    #[inline]
    pub fn mark_read(&self, id: &str) -> Call<MutationResultDto> {
        Call::json(&self.0, Method::POST, "/v1/notify/items/{id}/read", &[&id])
    }

    /// Tique de fallback do sininho.
    ///
    /// Responde sem corpo: o que interessa vem nos headers `X-Fz-Notify-Unread` e
    /// `X-Fz-Notify-Seq`, os mesmos que qualquer resposta autenticada carrega. Existe
    /// para a tela que só lê e não faz nenhuma outra chamada, e é pausado em aba
    /// oculta e reiniciado por qualquer outra resposta, para não virar polling.
    ///
    /// Rota: `GET /v1/notify/ping`
    #[inline]
    pub fn ping(&self) -> Call<()> {
        Call::empty(&self.0, Method::GET, "/v1/notify/ping", &[])
    }

    /// Registra ou renova o aparelho da sessão para o push.
    ///
    /// O token é único: registrar um token que já existe o move para esta conta.
    /// O app chama a cada abertura com rede; registro sem renovar por 30 dias sai.
    ///
    /// Rota: `PUT /v1/notify/push-devices`
    #[inline]
    pub fn register_push_device(&self, body: &RegisterPushDeviceBody) -> Call<()> {
        let mut call = Call::empty(&self.0, Method::PUT, "/v1/notify/push-devices", &[]);
        call.set_json(body);
        call
    }

    /// Tira o aparelho do usuário corrente. Idempotente, para o "Sair" nunca
    /// falhar por causa do push.
    ///
    /// Apaga o token de push do aparelho da pessoa da sessão. Token desconhecido
    /// também responde sucesso.
    ///
    /// - `token`: Token do provedor, codificado para caminho
    ///
    /// Rota: `DELETE /v1/notify/push-devices/{token}`
    #[inline]
    pub fn remove_push_device(&self, token: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/notify/push-devices/{token}",
            &[&token],
        )
    }

    /// Silencia (ou reativa) um tipo de evento para o usuário corrente.
    ///
    /// Devolve o documento **inteiro** de volta: a tela fica coerente com um
    /// round-trip, sem um segundo `GET` que poderia cruzar com outra aba.
    ///
    /// - `event_type`: Tipo de evento BASE do catálogo
    ///
    /// Rota: `PUT /v1/notify/preferences/{event_type}`
    #[inline]
    pub fn set_preference(
        &self,
        event_type: &str,
        body: &SetPreferenceBody,
    ) -> Call<PreferencesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/notify/preferences/{event_type}",
            &[&event_type],
        );
        call.set_json(body);
        call
    }

    /// Silencia (ou reativa) o push de um tipo sem mexer no sininho.
    ///
    /// Grava a preferência de push do tipo de evento para a pessoa da sessão. O
    /// sininho continua como está.
    ///
    /// - `event_type`: Tipo de evento BASE do catálogo
    ///
    /// Rota: `PUT /v1/notify/push-preferences/{event_type}`
    #[inline]
    pub fn set_push_preference(
        &self,
        event_type: &str,
        body: &SetPreferenceBody,
    ) -> Call<PreferencesDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/notify/push-preferences/{event_type}",
            &[&event_type],
        );
        call.set_json(body);
        call
    }
}
