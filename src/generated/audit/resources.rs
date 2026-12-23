//! Rotas do módulo `audit`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AuditCaptureCatalogDto, AuditCapturePolicy, AuditCapturePolicyUpdateBody,
    AuditChainVerificationDto, AuditRetentionPolicy, AuditRetentionPolicyUpdateBody,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `audit`. Acesso: `fz.audit()`.
#[derive(Debug, Clone)]
pub struct Audit(pub(crate) Ferrazio);

impl Audit {
    /// `GET /v1/audit/archives/{file_id}/download`: baixa um arquivo diário.
    ///
    /// Baixa o zip de um dia da trilha da organização ativa.
    ///
    /// O zip tem um arquivo JSON Lines por hora do dia (alterações e acessos, na
    /// ordem em que entraram na trilha) e um `manifesto.json` com a contagem e o
    /// SHA-256 de cada um. Ele mora no Files da organização como arquivo do
    /// sistema, e quem o serve é a auditoria: só quem lê a trilha baixa.
    ///
    /// - `file_id`: Id do arquivo diário (de `GET /v1/audit/archives`)
    ///
    /// Rota: `GET /v1/audit/archives/{file_id}/download`
    #[inline]
    pub fn download_daily_archive(&self, file_id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/audit/archives/{file_id}/download",
            &[&file_id],
        )
    }

    /// `GET /v1/audit/capture-policy`: o que a trilha da organização ativa grava.
    ///
    /// Mostra a política de captura da auditoria: o que é gravado e o que não é.
    ///
    /// Sem troca nenhuma, a resposta é a padrão (`ALL` nos dois modos, versão 0):
    /// tudo é gravado. O histórico de trocas, com o antes e o depois de cada uma,
    /// está na própria trilha: `GET /v1/audit/events?entity_type=AUDIT_CAPTURE_POLICY`.
    ///
    /// Rota: `GET /v1/audit/capture-policy`
    #[inline]
    pub fn get_capture_policy(&self) -> Call<AuditCapturePolicy> {
        Call::json(&self.0, Method::GET, "/v1/audit/capture-policy", &[])
    }

    /// `GET /v1/audit/retention-policy`: por quanto tempo a trilha fica no banco.
    ///
    /// Mostra a retenção no banco da auditoria da organização ativa.
    ///
    /// Todo dia fechado vira um arquivo no Files (`GET /v1/audit/archives`) e fica
    /// no banco pelos dias da retenção, para a busca da tela. Sem troca nenhuma, a
    /// resposta é a padrão (`included_days`, versão 0). O que passa dos dias
    /// incluídos ocupa o banco e o Files ao mesmo tempo, e vem medido em
    /// `events_beyond_included` e `requests_beyond_included`.
    ///
    /// Rota: `GET /v1/audit/retention-policy`
    #[inline]
    pub fn get_retention_policy(&self) -> Call<AuditRetentionPolicy> {
        Call::json(&self.0, Method::GET, "/v1/audit/retention-policy", &[])
    }

    /// `GET /v1/audit/capture-catalog`: o que dá para escolher na política.
    ///
    /// Lista os tipos de evento da auditoria que podem entrar numa regra.
    ///
    /// Os tipos vêm agrupados por módulo, cada um com a descrição do que grava e
    /// as ações conhecidas. Tipo sem ações listadas é escolhido inteiro. `actions`
    /// no topo traz o nome de toda ação conhecida, para a busca filtrar e mostrar
    /// pelo nome.
    ///
    /// Rota: `GET /v1/audit/capture-catalog`
    #[inline]
    pub fn list_capture_catalog(&self) -> Call<AuditCaptureCatalogDto> {
        Call::json(&self.0, Method::GET, "/v1/audit/capture-catalog", &[])
    }

    /// `GET /v1/audit/archives`: os arquivos diários da organização ativa.
    ///
    /// Lista o zip de cada dia da trilha, do mais novo para o mais antigo.
    ///
    /// A trilha fica no banco só pelo prazo de retenção (`retention_days`). Todo
    /// dia fechado vira um zip no Files da organização, com um arquivo por hora; o
    /// que é mais antigo que `searchable_from` existe só nesses arquivos.
    ///
    /// Rota: `GET /v1/audit/archives`
    #[inline]
    pub fn list_daily_archives(&self) -> ops::ListDailyArchives {
        ops::ListDailyArchives(Call::json(&self.0, Method::GET, "/v1/audit/archives", &[]))
    }

    /// `GET /v1/audit/requests`: audits de requisição visíveis na organização ativa (keyset).
    ///
    /// Lista as requisições auditadas, paginadas por cursor opaco e filtráveis.
    ///
    /// É a visão por chamada: quem chamou o quê, quando e de onde. Entram os
    /// acessos da organização ativa e os que não têm organização (fatos da conta);
    /// os de outra organização da mesma conta não aparecem.
    ///
    /// Rota: `GET /v1/audit/requests`
    #[inline]
    pub fn list_requests(&self) -> ops::ListRequests {
        ops::ListRequests(Call::json(&self.0, Method::GET, "/v1/audit/requests", &[]))
    }

    /// `GET /v1/audit/events` - write-events do tenant, filtráveis; agrupar por
    /// `correlation_id` = "tudo que a requisição X alterou".
    ///
    /// Lista os eventos de escrita do tenant, com filtros.
    ///
    /// Agrupar por `correlation_id` responde "tudo o que a requisição X alterou",
    /// incluindo o que ela alterou em outros serviços: é o mesmo id que atravessa a
    /// cadeia inteira, e é o que transforma eventos soltos em uma história.
    ///
    /// Rota: `GET /v1/audit/events`
    #[inline]
    pub fn list_write_events(&self) -> ops::ListWriteEvents {
        ops::ListWriteEvents(Call::json(&self.0, Method::GET, "/v1/audit/events", &[]))
    }

    /// `PUT /v1/audit/capture-policy`: escolhe o que a trilha da organização grava.
    ///
    /// Troca a política de captura da auditoria da organização ativa.
    ///
    /// `ALL` grava tudo, `ONLY` grava só o que casa com as regras e `ALL_EXCEPT`
    /// grava tudo menos o que casa. O fato descartado não é gravado nem cobrado.
    /// A troca vale para os fatos que acontecerem dali em diante, e ela mesma fica
    /// gravada na trilha (quem, quando, antes e depois), sem regra que a esconda.
    /// Troca que não muda nada não gera versão.
    ///
    /// Rota: `PUT /v1/audit/capture-policy`
    #[inline]
    pub fn update_capture_policy(
        &self,
        body: &AuditCapturePolicyUpdateBody,
    ) -> Call<AuditCapturePolicy> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/audit/capture-policy", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/audit/retention-policy`: escolhe por quanto tempo a trilha fica no banco.
    ///
    /// Troca a retenção no banco da auditoria da organização ativa.
    ///
    /// Vale no próximo ciclo do expurgo: encurtar tira do banco os dias que
    /// passaram do prazo novo (eles seguem nos arquivos diários); alongar não traz
    /// de volta o que já saiu. A troca fica gravada na trilha (quem, quando, antes
    /// e depois). Troca que não muda nada não gera versão.
    ///
    /// Rota: `PUT /v1/audit/retention-policy`
    #[inline]
    pub fn update_retention_policy(
        &self,
        body: &AuditRetentionPolicyUpdateBody,
    ) -> Call<AuditRetentionPolicy> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/audit/retention-policy", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/audit/entities/{type}/{id}/verify` - verifica a cadeia da entidade.
    ///
    /// Verifica a cadeia de hashes da entidade e diz se ela está íntegra.
    ///
    /// A trilha é encadeada: cada evento carrega o hash do anterior, então apagar ou
    /// editar um evento no meio quebra tudo o que veio depois. Esta rota é o que
    /// transforma essa propriedade em resposta verificável, em vez de promessa.
    ///
    /// Três campos dizem o que foi conferido além do encadeamento: `sealed` é
    /// `true` quando a cadeia foi confrontada com a cabeça selada (contagem e
    /// último elo, o que pega o corte do fim da cadeia); `total_count` é quantos
    /// elos a cadeia já teve; e `pruned_count` é quantos a retenção já expurgou do
    /// começo. Íntegra com `pruned_count` maior que zero quer dizer que o
    /// histórico anterior expirou, não que foi adulterado.
    ///
    /// - `entity_type`: Tipo da entidade
    /// - `entity_id`: ID da entidade
    ///
    /// Rota: `GET /v1/audit/entities/{entity_type}/{entity_id}/verify`
    #[inline]
    pub fn verify_chain(
        &self,
        entity_type: &str,
        entity_id: &str,
    ) -> Call<AuditChainVerificationDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/audit/entities/{entity_type}/{entity_id}/verify",
            &[&entity_type, &entity_id],
        )
    }
}
