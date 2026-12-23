//! Rotas do módulo `support`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{OnBehalfReportBody, OnBehalfTicketDto, ReplyBody, TicketDto};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `support`. Acesso: `fz.support()`.
#[derive(Debug, Clone)]
pub struct Support(pub(crate) Ferrazio);

impl Support {
    /// Acha o chamado pelo código do incidente que a tela de erro mostrou.
    ///
    /// A mesma pessoa que esbarra duas vezes no mesmo defeito tem um chamado só:
    /// qualquer um dos códigos leva a ele. O incidente chega ao suporte em segundo
    /// plano, então logo depois do erro esta rota pode responder `404` por alguns
    /// segundos.
    ///
    /// - `code`: Código do incidente (o `trace_id`, 32 hexadecimais) que a tela de erro mostrou
    ///
    /// Rota: `GET /v1/support/incidents/{code}`
    #[inline]
    pub fn get_by_incident(&self, code: &str) -> Call<TicketDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/support/incidents/{code}",
            &[&code],
        )
    }

    /// O app interno lê um chamado que abriu em nome da pessoa.
    ///
    /// Revalida a membership a cada leitura e lê com o contexto da pessoa:
    /// chamado de outra pessoa responde `404`, igual a um inexistente.
    ///
    /// - `ticket_id`: Id do chamado
    ///
    /// Rota: `GET /v1/support/tickets/on-behalf/{ticket_id}`
    #[inline]
    pub fn get_on_behalf(
        &self,
        ticket_id: &str,
        user_id: &str,
        organization_id: &str,
    ) -> Call<TicketDto> {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/support/tickets/on-behalf/{ticket_id}",
            &[&ticket_id],
        );
        call.set_query("user_id", &user_id);
        call.set_query("organization_id", &organization_id);
        call
    }

    /// Lê um chamado da pessoa, com a conversa inteira.
    ///
    /// A conversa vem em ordem de envio, com as mensagens da pessoa e as da
    /// equipe. Chamado de outra pessoa responde `404`, igual a um inexistente.
    ///
    /// - `id`: Id do chamado
    ///
    /// Rota: `GET /v1/support/tickets/{id}`
    #[inline]
    pub fn get_ticket(&self, id: &str) -> Call<TicketDto> {
        Call::json(&self.0, Method::GET, "/v1/support/tickets/{id}", &[&id])
    }

    /// Lista os chamados da pessoa, do mais recente para o mais antigo.
    ///
    /// Todo chamado aqui foi aberto pela plataforma, num erro inesperado que
    /// aconteceu com esta pessoa. A listagem traz a situação e o código do
    /// incidente, sem a conversa; a conversa vem na leitura de um chamado.
    ///
    /// Rota: `GET /v1/support/tickets`
    #[inline]
    pub fn list_tickets(&self) -> ops::ListTickets {
        ops::ListTickets(Call::json(&self.0, Method::GET, "/v1/support/tickets", &[]))
    }

    /// Responde no chamado.
    ///
    /// A vez passa para a equipe (`open`), inclusive num chamado resolvido, que
    /// reabre. Se o mesmo problema já tem outro chamado aberto desta pessoa, a
    /// reabertura é recusada com `412`. Repetir a mesma mensagem logo depois de
    /// enviá-la (até 30 s, sem outra no meio) devolve o chamado sem gravar de novo. O detalhe traz as 200 mensagens mais recentes.
    ///
    /// - `id`: Id do chamado
    ///
    /// Rota: `POST /v1/support/tickets/{id}/messages`
    #[inline]
    pub fn reply(&self, id: &str, body: &ReplyBody) -> Call<TicketDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/support/tickets/{id}/messages",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// O app interno abre um chamado em nome da pessoa.
    ///
    /// Revalida a membership e a permissão `ia.documentacao.conectar` a cada
    /// relato. O chamado fica da pessoa: ela o vê em `/v1/support/tickets`.
    ///
    /// Rota: `POST /v1/support/tickets/on-behalf`
    #[inline]
    pub fn report_on_behalf(&self, body: &OnBehalfReportBody) -> Call<OnBehalfTicketDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/support/tickets/on-behalf", &[]);
        call.set_json(body);
        call
    }
}
