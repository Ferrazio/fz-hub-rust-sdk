//! Rotas do módulo `mailer`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AccountTemplatesListDto, ActivateStandardTemplateVersionBody,
    ActivateStandardTemplateVersionDto, AddEmailSuppressionBody, CreateTemplateBody,
    DeleteSenderConfigResultDto, DeleteTemplateResultDto, EmailSuppressionDto, GetSenderConfigDto,
    ListSenderConfigsDto, PreviewResultDto, PreviewTemplateBody, RemoveEmailSuppressionResultDto,
    SaveStandardTemplateVersionBody, SendEmailBody, SendTestBody, SendTestResultDto,
    SenderConfigDto, SetSenderConfigBody, StandardTemplateVersionDto, TemplateDto,
    UpdateTemplateBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `mailer`. Acesso: `fz.mailer()`.
#[derive(Debug, Clone)]
pub struct Mailer(pub(crate) Ferrazio);

impl Mailer {
    /// Rotas de `mailer.deliveries`.
    pub fn deliveries(&self) -> Deliveries {
        Deliveries(self.0.clone())
    }

    /// Rotas de `mailer.emails`.
    pub fn emails(&self) -> Emails {
        Emails(self.0.clone())
    }

    /// Rotas de `mailer.sender_config`.
    pub fn sender_config(&self) -> SenderConfig {
        SenderConfig(self.0.clone())
    }

    /// Rotas de `mailer.suppressions`.
    pub fn suppressions(&self) -> Suppressions {
        Suppressions(self.0.clone())
    }

    /// Rotas de `mailer.templates`.
    pub fn templates(&self) -> Templates {
        Templates(self.0.clone())
    }
}

/// Rotas de `mailer.deliveries`. Acesso: `fz.mailer().deliveries()`.
#[derive(Debug, Clone)]
pub struct Deliveries(pub(crate) Ferrazio);

impl Deliveries {
    /// Lista o Histórico de envios do tenant com paginação por cursor.
    ///
    /// Histórico de envios do tenant, paginado por cursor opaco: o que foi enviado,
    /// para quem, quando e com qual desfecho.
    ///
    /// É leitura de auditoria, não fila: não reenvia nem cancela nada.
    ///
    /// Os filtros se somam. Filtro que não dá para entender (situação desconhecida,
    /// data fora do formato, período invertido) é recusado com `422`, nunca ignorado.
    ///
    /// Rota: `GET /v1/mailer/deliveries`
    #[inline]
    pub fn list(&self) -> ops::DeliveriesList {
        ops::DeliveriesList(Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/deliveries",
            &[],
        ))
    }
}

/// Rotas de `mailer.emails`. Acesso: `fz.mailer().emails()`.
#[derive(Debug, Clone)]
pub struct Emails(pub(crate) Ferrazio);

impl Emails {
    /// Diz, sem enviar nada, se o envio direto funciona para quem chama.
    ///
    /// Feita para a integração decidir se liga um recurso que depende de e-mail
    /// (o "esqueci a senha" de uma loja, por exemplo) antes do primeiro envio. A
    /// permissão é a mesma do envio (`mailer.disparos.envio.create`): um `403`
    /// aqui quer dizer que a chave não pode enviar. Com a permissão, `ready` diz
    /// se a organização corrente (ou o tenant) tem SMTP próprio pelo qual o envio
    /// sairia, contando a reserva de chave; sem ele o envio devolveria
    /// `412 sender_not_configured`. Não revela nada do
    /// remetente além disso.
    ///
    /// Rota: `GET /v1/mailer/emails/readiness`
    #[inline]
    pub fn readiness(&self) -> ops::EmailsReadiness {
        ops::EmailsReadiness(Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/emails/readiness",
            &[],
        ))
    }

    /// Envia um e-mail pronto, em nome do tenant ou da organização.
    ///
    /// O assunto e o corpo chegam prontos e não passam por template. O e-mail sai
    /// pelo SMTP próprio da organização corrente (ou do tenant, quando a
    /// organização não tem um); sem nenhum dos dois o pedido é recusado com
    /// `412 sender_not_configured`, porque a plataforma nunca envia em nome
    /// próprio no lugar do cliente. Destinatário na lista de supressão
    /// é recusado com `412 recipient_suppressed`, e cada tenant ou organização tem
    /// um teto de envios por hora (`429`).
    ///
    /// A resposta `202` quer dizer "na fila": a entrega é assíncrona, com a mesma
    /// retentativa e o mesmo histórico de qualquer e-mail. Permissão
    /// `mailer.disparos.envio.create`.
    ///
    /// Com chave de idempotência (no corpo ou no cabeçalho), a repetição depois de
    /// resposta perdida ou `503` devolve o mesmo `id` em vez de enviar de novo.
    ///
    /// Rota: `POST /v1/mailer/emails`
    #[inline]
    pub fn send(&self, body: &SendEmailBody) -> ops::EmailsSend {
        let mut call = Call::json(&self.0, Method::POST, "/v1/mailer/emails", &[]);
        call.set_json(body);
        ops::EmailsSend(call)
    }
}

/// Rotas de `mailer.sender_config`. Acesso: `fz.mailer().sender_config()`.
#[derive(Debug, Clone)]
pub struct SenderConfig(pub(crate) Ferrazio);

impl SenderConfig {
    /// Remove o remetente desta chave.
    ///
    /// Atua no escopo exato da sessão. Na organização, a chave volta a herdar o
    /// tenant; sem a chave em nenhum nível, o e-mail que a pede sai pelo `contact`
    /// e depois pelo `no_reply`. Permissão `mailer.configuracoes.remetente.manage`.
    ///
    /// - `sender_key`: `contact`, `no_reply` ou uma chave do cliente
    ///
    /// Rota: `DELETE /v1/mailer/senders/{sender_key}`
    #[inline]
    pub fn delete_by_key(&self, sender_key: &str) -> Call<DeleteSenderConfigResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/mailer/senders/{sender_key}",
            &[&sender_key],
        )
    }

    /// Remove o remetente `contact` da sessão.
    ///
    /// Atua no escopo exato da sessão. É o mesmo que
    /// `DELETE /v1/mailer/senders/contact`. Permissão
    /// `mailer.configuracoes.remetente.manage`.
    ///
    /// Rota: `DELETE /v1/mailer/sender-config`
    #[inline]
    pub fn delete_one(&self) -> Call<DeleteSenderConfigResultDto> {
        Call::json(&self.0, Method::DELETE, "/v1/mailer/sender-config", &[])
    }

    /// Consulta um remetente pela chave.
    ///
    /// A organização corrente vence o tenant na mesma chave. Não aplica a reserva
    /// do envio: `found = false` diz que esta chave não existe, mesmo que o e-mail
    /// que a pede ainda saia pelo `contact`. Permissão
    /// `mailer.configuracoes.remetente.read`.
    ///
    /// - `sender_key`: `contact`, `no_reply` ou uma chave do cliente (minúsculas, dígitos e `_`, até 32)
    ///
    /// Rota: `GET /v1/mailer/senders/{sender_key}`
    #[inline]
    pub fn get_by_key(&self, sender_key: &str) -> Call<GetSenderConfigDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/senders/{sender_key}",
            &[&sender_key],
        )
    }

    /// Consulta o remetente `contact` da sessão.
    ///
    /// Organização corrente, com fallback ao tenant. É o mesmo que
    /// `GET /v1/mailer/senders/contact`, mantido para a tela que só conhece um
    /// remetente. `found = false` sem nenhum outro remetente no escopo é o estado
    /// em que o e-mail de negócio falha (`sender_not_configured`). Permissão
    /// `mailer.configuracoes.remetente.read`.
    ///
    /// Rota: `GET /v1/mailer/sender-config`
    #[inline]
    pub fn get_one(&self) -> Call<GetSenderConfigDto> {
        Call::json(&self.0, Method::GET, "/v1/mailer/sender-config", &[])
    }

    /// Lista os remetentes da sessão, um por chave.
    ///
    /// Traz os da organização corrente e, nas chaves que ela não sobrepôs, os do
    /// tenant (`scope` diz de onde veio cada um). Permissão
    /// `mailer.configuracoes.remetente.read`.
    ///
    /// Rota: `GET /v1/mailer/senders`
    #[inline]
    pub fn list(&self) -> Call<ListSenderConfigsDto> {
        Call::json(&self.0, Method::GET, "/v1/mailer/senders", &[])
    }

    /// Grava o remetente `contact` da sessão.
    ///
    /// Grava no escopo exato da sessão, sem cascata na escrita: logado numa
    /// organização, cria (ou substitui) a exceção dela sem mudar o tenant. É o
    /// mesmo que `PUT /v1/mailer/senders/contact`. Permissão
    /// `mailer.configuracoes.remetente.manage`.
    ///
    /// Rota: `PUT /v1/mailer/sender-config`
    #[inline]
    pub fn set(&self, body: &SetSenderConfigBody) -> Call<SenderConfigDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/mailer/sender-config", &[]);
        call.set_json(body);
        call
    }

    /// Grava (upsert) o remetente desta chave.
    ///
    /// Grava no escopo exato da sessão, sem cascata na escrita. A senha de uma
    /// chave do tenant não vale para a mesma chave da organização: a primeira
    /// gravação de cada chave em cada escopo exige senha. Cada escopo tem até 20
    /// remetentes. Permissão `mailer.configuracoes.remetente.manage`.
    ///
    /// - `sender_key`: `contact`, `no_reply` ou uma chave do cliente (minúsculas, dígitos e `_`, até 32)
    ///
    /// Rota: `PUT /v1/mailer/senders/{sender_key}`
    #[inline]
    pub fn set_by_key(
        &self,
        sender_key: &str,
        body: &SetSenderConfigBody,
    ) -> Call<SenderConfigDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/mailer/senders/{sender_key}",
            &[&sender_key],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `mailer.suppressions`. Acesso: `fz.mailer().suppressions()`.
#[derive(Debug, Clone)]
pub struct Suppressions(pub(crate) Ferrazio);

impl Suppressions {
    /// Inclui um endereço na lista de supressão do escopo da sessão.
    ///
    /// Idempotente: incluir de novo só atualiza o motivo. A partir daqui o envio
    /// direto para esse endereço é recusado com `412 recipient_suppressed`.
    /// Permissão `mailer.disparos.supressao.manage`.
    ///
    /// Rota: `POST /v1/mailer/suppressions`
    #[inline]
    pub fn add(&self, body: &AddEmailSuppressionBody) -> Call<EmailSuppressionDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/mailer/suppressions", &[]);
        call.set_json(body);
        call
    }

    /// Lista os endereços suprimidos do escopo da sessão.
    ///
    /// Mostra o escopo exato: logado numa organização, só as linhas dela (as do
    /// tenant também valem para ela, e aparecem logado no tenant). Permissão
    /// `mailer.disparos.supressao.read`.
    ///
    /// Rota: `GET /v1/mailer/suppressions`
    #[inline]
    pub fn list(&self) -> ops::SuppressionsList {
        ops::SuppressionsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/suppressions",
            &[],
        ))
    }

    /// Tira um endereço da lista de supressão do escopo da sessão.
    ///
    /// Atua só no escopo exato: logado numa organização, uma linha do tenant
    /// continua valendo. `removed = false` quando o endereço não estava na lista.
    /// Permissão `mailer.disparos.supressao.manage`.
    ///
    /// - `email`: Endereço a tirar da lista
    ///
    /// Rota: `DELETE /v1/mailer/suppressions/{email}`
    #[inline]
    pub fn remove(&self, email: &str) -> Call<RemoveEmailSuppressionResultDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/mailer/suppressions/{email}",
            &[&email],
        )
    }
}

/// Rotas de `mailer.templates`. Acesso: `fz.mailer().templates()`.
#[derive(Debug, Clone)]
pub struct Templates(pub(crate) Ferrazio);

impl Templates {
    /// Cria um Template de email.
    ///
    /// Retorna `201 Created` com o `TemplateDto`.
    ///
    /// Rota: `POST /v1/mailer/templates`
    #[inline]
    pub fn create(&self, body: &CreateTemplateBody) -> Call<TemplateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/mailer/templates", &[]);
        call.set_json(body);
        call
    }

    /// Remove um Template (soft-delete).
    ///
    /// Remoção lógica. O histórico de envios continua apontando para o template, que é
    /// o que permite explicar depois o que cada pessoa recebeu.
    ///
    /// Gatilho que aponta para um template removido para de enviar: remover template em
    /// uso é a forma mais silenciosa de desligar uma notificação.
    ///
    /// - `id`: Template
    ///
    /// Rota: `DELETE /v1/mailer/templates/{id}`
    #[inline]
    pub fn delete_one(&self, id: &str) -> Call<DeleteTemplateResultDto> {
        Call::json(&self.0, Method::DELETE, "/v1/mailer/templates/{id}", &[&id])
    }

    /// Busca um Template por ID.
    ///
    /// Devolve um template pelo id, com o corpo e as variáveis que ele espera.
    ///
    /// - `id`: Template
    ///
    /// Rota: `GET /v1/mailer/templates/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<TemplateDto> {
        Call::json(&self.0, Method::GET, "/v1/mailer/templates/{id}", &[&id])
    }

    /// Lista Templates do tenant com paginação por cursor.
    ///
    /// Lista os templates de e-mail do tenant com paginação por cursor opaco.
    ///
    /// Com `summary=true` os corpos voltam vazios: é o que serve a uma lista de
    /// nomes e chaves, sem trazer o HTML de cada template.
    ///
    /// Rota: `GET /v1/mailer/templates`
    #[inline]
    pub fn list(&self) -> ops::TemplatesList {
        ops::TemplatesList(Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/templates",
            &[],
        ))
    }

    /// Lista os templates embutidos dos e-mails de acesso.
    ///
    /// Convite, redefinição de senha e boas-vindas saem com um template embutido
    /// quando o tenant não tem um próprio com a mesma chave. Eles não moram no
    /// banco, então não aparecem em `GET /v1/mailer/templates`.
    ///
    /// `overridden` diz se o escopo da sessão já tem um template ativo com a chave.
    /// Para trocar o texto, crie um template com a mesma `template_key`: ele passa
    /// a valer no lugar do embutido.
    ///
    /// Rota: `GET /v1/mailer/account-templates`
    #[inline]
    pub fn list_account(&self) -> Call<AccountTemplatesListDto> {
        Call::json(&self.0, Method::GET, "/v1/mailer/account-templates", &[])
    }

    /// Pré-visualiza um rascunho de template (não persiste).
    ///
    /// Renderiza os fragmentos com as variáveis de exemplo via o mesmo motor
    /// Jinja do worker, em modo **leniente**: variável faltando vira texto
    /// vazio, para o editor mostrar o resultado enquanto as variáveis ainda não
    /// foram preenchidas. Erro de sintaxe ou modelo caro demais sai `422`, com a
    /// linha no texto, antes de salvar.
    ///
    /// Rota: `POST /v1/mailer/templates/preview`
    #[inline]
    pub fn preview(&self, body: &PreviewTemplateBody) -> Call<PreviewResultDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/mailer/templates/preview", &[]);
        call.set_json(body);
        call
    }

    /// Enfileira um disparo de **teste** de um template salvo.
    ///
    /// Retorna `202 Accepted` (assíncrono).
    ///
    /// - `key`: template_key do template a testar
    ///
    /// Rota: `POST /v1/mailer/templates/{key}/test`
    #[inline]
    pub fn send_test(&self, key: &str, body: &SendTestBody) -> Call<SendTestResultDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/mailer/templates/{key}/test",
            &[&key],
        );
        call.set_json(body);
        call
    }

    /// Lista as chaves de e-mail padrão.
    ///
    /// Cada chave traz o contrato de variáveis, o modelo embutido da Ferrazio e a
    /// versão própria ativa no escopo (`0` = sai o embutido).
    ///
    /// Rota: `GET /v1/mailer/standard-templates`
    #[inline]
    pub fn standard_list(&self) -> ops::TemplatesStandardList {
        ops::TemplatesStandardList(Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/standard-templates",
            &[],
        ))
    }

    /// Ativa uma versão (ou volta ao embutido com `0`).
    ///
    /// É também o rollback: ativar uma versão anterior a põe de volta no ar.
    ///
    /// - `key`: Chave padrão
    /// - `version`: Versão a ativar; `0` = volta o embutido da Ferrazio
    ///
    /// Rota: `POST /v1/mailer/standard-templates/{key}/versions/{version}/activate`
    #[inline]
    pub fn standard_version_activate(
        &self,
        key: &str,
        version: i32,
        body: &ActivateStandardTemplateVersionBody,
    ) -> Call<ActivateStandardTemplateVersionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/mailer/standard-templates/{key}/versions/{version}/activate",
            &[&key, &version],
        );
        call.set_json(body);
        call
    }

    /// Grava uma versão nova do modelo próprio de uma chave padrão.
    ///
    /// Toda gravação cria uma versão; nenhuma é editada. Com `activate = true` a
    /// versão nova passa a valer na hora; sem, fica guardada até ser ativada.
    ///
    /// - `key`: Chave padrão
    ///
    /// Rota: `POST /v1/mailer/standard-templates/{key}/versions`
    #[inline]
    pub fn standard_version_save(
        &self,
        key: &str,
        body: &SaveStandardTemplateVersionBody,
    ) -> Call<StandardTemplateVersionDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/mailer/standard-templates/{key}/versions",
            &[&key],
        );
        call.set_json(body);
        call
    }

    /// Lista as versões do modelo próprio de uma chave padrão.
    ///
    /// Da mais nova para a mais antiga, só do escopo pedido (sem cair da
    /// organização no tenant). `is_active` marca a que sai no envio; nenhuma
    /// ativa = vale o modelo de cima (o do tenant ou o embutido da Ferrazio).
    ///
    /// - `key`: Chave padrão
    ///
    /// Rota: `GET /v1/mailer/standard-templates/{key}/versions`
    #[inline]
    pub fn standard_versions_list(&self, key: &str) -> ops::TemplatesStandardVersionsList {
        ops::TemplatesStandardVersionsList(Call::json(
            &self.0,
            Method::GET,
            "/v1/mailer/standard-templates/{key}/versions",
            &[&key],
        ))
    }

    /// Atualiza um Template (PUT - campos completos).
    ///
    /// Substituição completa: o template enviado passa a ser o template.
    ///
    /// Envios já feitos não mudam, porque o conteúdo foi renderizado no momento do
    /// disparo. Editar aqui só afeta o que for enviado daqui em diante.
    ///
    /// - `id`: Template
    ///
    /// Rota: `PUT /v1/mailer/templates/{id}`
    #[inline]
    pub fn update(&self, id: &str, body: &UpdateTemplateBody) -> Call<TemplateDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/mailer/templates/{id}", &[&id]);
        call.set_json(body);
        call
    }
}
