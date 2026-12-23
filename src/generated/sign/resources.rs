//! Rotas do módulo `sign`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    SignAcceptMarksBody, SignAgentAckDto, SignAgentCertificatesBody, SignAgentJobDto,
    SignAgentPairBody, SignAgentPairedDto, SignAgentSignatureBody, SignBatchBody,
    SignBatchDetailDto, SignCancelBody, SignCodeSentDto, SignCopyRequestBody, SignCopyRequestedDto,
    SignDeclineBody, SignDiscardBody, SignDiscardDto, SignEnvelopeDetailDto, SignEnvelopeMeta,
    SignExtendBody, SignFieldBody, SignFieldDto, SignFieldUpdateBody, SignFormDetailDto,
    SignFormMeta, SignFormUpdateBody, SignFromFormBody, SignFromTemplateBody, SignIcpAgentBegunDto,
    SignIcpAgentRequestBody, SignIcpAgentStateDto, SignIcpAgentStatusBody, SignIcpPrepareBody,
    SignIcpPreparedDto, SignImportDto, SignImportMeta, SignInviteDto, SignMailOpenBody,
    SignMoveBody, SignPagesDto, SignPagesMeta, SignPasskeyStartedDto, SignReceivedDto,
    SignSealKeysDto, SignSettingsBody, SignSettingsDto, SignSignatureBody, SignTemplateBody,
    SignTemplateDraftPreviewBody, SignTemplateDto, SignTemplatePreviewBody, SignTemplateUpdateBody,
    SignVaultBody, SignVaultDetailDto, SignVaultMemberBody, SignVaultOpeningDto, SignVaultSavedDto,
    SignVaultUnlockBody, SignVaultsDto,
};
use crate::{Call, Ferrazio, FilePart, RawResponse};
use reqwest::Method;

/// Rotas de `sign`. Acesso: `fz.sign()`.
#[derive(Debug, Clone)]
pub struct Sign(pub(crate) Ferrazio);

impl Sign {
    /// Rotas de `sign.batches`.
    pub fn batches(&self) -> Batches {
        Batches(self.0.clone())
    }

    /// Rotas de `sign.envelopes`.
    pub fn envelopes(&self) -> Envelopes {
        Envelopes(self.0.clone())
    }

    /// Rotas de `sign.forms`.
    pub fn forms(&self) -> Forms {
        Forms(self.0.clone())
    }

    /// Rotas de `sign.public`.
    pub fn public(&self) -> Public {
        Public(self.0.clone())
    }

    /// Rotas de `sign.received`.
    pub fn received(&self) -> Received {
        Received(self.0.clone())
    }

    /// Rotas de `sign.settings`.
    pub fn settings(&self) -> Settings {
        Settings(self.0.clone())
    }

    /// Rotas de `sign.templates`.
    pub fn templates(&self) -> Templates {
        Templates(self.0.clone())
    }

    /// Rotas de `sign.vaults`.
    pub fn vaults(&self) -> Vaults {
        Vaults(self.0.clone())
    }
}

/// Rotas de `sign.batches`. Acesso: `fz.sign().batches()`.
#[derive(Debug, Clone)]
pub struct Batches(pub(crate) Ferrazio);

impl Batches {
    /// `POST /v1/sign/batches/{id}/cancel` - cancela um lote.
    ///
    /// As linhas que ainda esperam não saem mais. Os envelopes que já nasceram
    /// ficam como estão; cada um se cancela pela própria tela.
    ///
    /// - `id`: ID do lote (Snowflake)
    ///
    /// Rota: `POST /v1/sign/batches/{id}/cancel`
    #[inline]
    pub fn cancel_sign_batch(&self, id: &str) -> Call<SignBatchDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/batches/{id}/cancel",
            &[&id],
        )
    }

    /// `POST /v1/sign/batches` - cria um lote de envelopes a partir de um modelo, um por linha.
    ///
    /// O lote inteiro é conferido agora: uma linha com valor ou pessoa recusada
    /// recusa o lote, apontando a linha. Depois cada linha vira um envelope em
    /// nome de quem criou o lote, como `POST /v1/sign/envelopes/from-template`
    /// faria, e o andamento se acompanha por `GET /v1/sign/batches/{id}`.
    /// Exige `sign.send`.
    ///
    /// Rota: `POST /v1/sign/batches`
    #[inline]
    pub fn create_sign_batch(&self, body: &SignBatchBody) -> ops::BatchesCreateSignBatch {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/batches", &[]);
        call.set_json(body);
        ops::BatchesCreateSignBatch(call)
    }

    /// `GET /v1/sign/batches/{id}` - abre um lote com o estado de cada linha.
    ///
    /// Cada linha do CSV diz se já virou envelope, e qual, ou por que falhou. Lote
    /// de outra organização responde como inexistente.
    ///
    /// - `id`: ID do lote (Snowflake)
    ///
    /// Rota: `GET /v1/sign/batches/{id}`
    #[inline]
    pub fn get_sign_batch(&self, id: &str) -> Call<SignBatchDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/batches/{id}", &[&id])
    }

    /// `GET /v1/sign/batches` - lista os lotes de envelopes, por cursor.
    ///
    /// Sem `sign.manage` a pessoa vê só os lotes que ela criou.
    ///
    /// Rota: `GET /v1/sign/batches`
    #[inline]
    pub fn list_sign_batches(&self) -> ops::BatchesListSignBatches {
        ops::BatchesListSignBatches(Call::json(&self.0, Method::GET, "/v1/sign/batches", &[]))
    }
}

/// Rotas de `sign.envelopes`. Acesso: `fz.sign().envelopes()`.
#[derive(Debug, Clone)]
pub struct Envelopes(pub(crate) Ferrazio);

impl Envelopes {
    /// `POST /v1/sign/envelopes/{id}/cancel` - cancela um rascunho ou um envelope enviado.
    ///
    /// Os links dos signatários deixam de valer na hora, e o motivo entra na
    /// cadeia de eventos. Envelope concluído não cancela. Cancelado não cobra.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/cancel`
    #[inline]
    pub fn cancel_sign_envelope(
        &self,
        id: &str,
        body: &SignCancelBody,
    ) -> Call<SignEnvelopeDetailDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sign/envelopes` - cria um envelope com o PDF (multipart: `meta` e `file`), em fluxo até o `sign`.
    ///
    /// O corpo é `multipart/form-data` com dois campos, **nesta ordem**: `meta`,
    /// um JSON no formato `SignEnvelopeMeta` (título, signatários, política,
    /// `document_size` e o resto), e `file`, o PDF. O nome do arquivo do campo
    /// `file` vira o nome do documento. Nome, e-mail e CPF dos signatários vão no
    /// corpo de propósito: query entra em log de acesso.
    ///
    /// O PDF não muda depois de recebido: o SHA-256 dele é o primeiro elo da
    /// cadeia de eventos. O serviço recusa PDF ilegível, com senha ou com
    /// conteúdo ativo. Com `send = true` os convites saem na mesma chamada.
    /// Exige organização na sessão e `sign.send`. Teto de 25 MiB.
    ///
    /// Rota: `POST /v1/sign/envelopes`
    #[inline]
    pub fn create_sign_envelope(
        &self,
        meta: &SignEnvelopeMeta,
        file: FilePart,
    ) -> ops::EnvelopesCreateSignEnvelope {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/envelopes", &[]);
        call.set_multipart(Some(meta), file);
        ops::EnvelopesCreateSignEnvelope(call)
    }

    /// `POST /v1/sign/envelopes/from-template` - cria um envelope com o documento gerado por um modelo.
    ///
    /// O documento é desenhado no serviço e segue o caminho do PDF enviado:
    /// Files, conferência, convites. Cada pessoa que assina ganha uma vaga no fim
    /// do documento, e a cadeia do envelope guarda a versão exata do modelo.
    /// Exige `sign.send`.
    ///
    /// Rota: `POST /v1/sign/envelopes/from-template`
    #[inline]
    pub fn create_sign_envelope_from_template(
        &self,
        body: &SignFromTemplateBody,
    ) -> ops::EnvelopesCreateSignEnvelopeFromTemplate {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/from-template",
            &[],
        );
        call.set_json(body);
        ops::EnvelopesCreateSignEnvelopeFromTemplate(call)
    }

    /// `POST /v1/sign/envelopes/{id}/discard` - descarta um envelope fechado.
    ///
    /// Apaga o envelope, os signatários e a cadeia de eventos, e deixa a lápide
    /// (hashes e datas, sem dado pessoal); o original sai do Files em seguida.
    /// Recusado, vencido e cancelado saem a qualquer hora; o concluído, só
    /// depois do fim da guarda. Exige `sign.manage`.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/discard`
    #[inline]
    pub fn discard_sign_envelope(&self, id: &str, body: &SignDiscardBody) -> Call<SignDiscardDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/discard",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sign/envelopes/{id}/document` - baixa o PDF original do envelope, ou o assinado.
    ///
    /// O serviço confere o SHA-256 antes do primeiro byte: arquivo que não bate
    /// com o hash do envelope não é servido. Com `?signed=true` sai o documento
    /// assinado, o original seguido dos selos visuais, conferido contra o selo;
    /// com `?complete=true`, o completo (o assinado com o certificado no fim).
    /// Sai como `attachment`, com `nosniff`.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `GET /v1/sign/envelopes/{id}/document`
    #[inline]
    pub fn download_sign_document(&self, id: &str) -> ops::EnvelopesDownloadSignDocument {
        ops::EnvelopesDownloadSignDocument(Call::raw(
            &self.0,
            Method::GET,
            "/v1/sign/envelopes/{id}/document",
            &[&id],
        ))
    }

    /// `GET /v1/sign/envelopes/{id}/package` - baixa o pacote de evidências (zip) de um envelope concluído.
    ///
    /// O pacote traz o documento, o manifesto selado, o relatório e a prova de
    /// hora quando já existe, e confere sozinho, sem depender da plataforma. Só
    /// existe depois de o envelope concluir e ser selado.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `GET /v1/sign/envelopes/{id}/package`
    #[inline]
    pub fn download_sign_package(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/sign/envelopes/{id}/package",
            &[&id],
        )
    }

    /// `POST /v1/sign/envelopes/{id}/extend` - prorroga o prazo e reenvia o convite a quem falta.
    ///
    /// Vale para envelope enviado e para vencido; o vencido volta a enviado. Quem
    /// já assinou continua assinado. Quem falta e pode assinar agora recebe um
    /// link novo, salvo quem recebeu um há menos de uma hora ou já recebeu dez.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/extend`
    #[inline]
    pub fn extend_sign_envelope(
        &self,
        id: &str,
        body: &SignExtendBody,
    ) -> Call<SignEnvelopeDetailDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/extend",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `GET /v1/sign/envelopes/{id}` - abre um envelope.
    ///
    /// Devolve o envelope, quem assina (com o estado de cada um) e a cadeia de
    /// eventos inteira, cada elo com o próprio hash. Envelope de outra
    /// organização responde `404`.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `GET /v1/sign/envelopes/{id}`
    #[inline]
    pub fn get_sign_envelope(&self, id: &str) -> Call<SignEnvelopeDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/envelopes/{id}", &[&id])
    }

    /// `GET /v1/sign/envelopes` - lista os envelopes da organização, por cursor.
    ///
    /// Filtra por estado, trecho do título e registro de origem (o módulo que
    /// pediu a assinatura). A página segue o contrato único de paginação: repita
    /// a chamada com `page_token = next_page_token` até ele voltar vazio.
    ///
    /// Rota: `GET /v1/sign/envelopes`
    #[inline]
    pub fn list_sign_envelopes(&self) -> ops::EnvelopesListSignEnvelopes {
        ops::EnvelopesListSignEnvelopes(Call::json(&self.0, Method::GET, "/v1/sign/envelopes", &[]))
    }

    /// `POST /v1/sign/envelopes/{id}/move` - leva o envelope para outro cofre.
    ///
    /// Pede papel de editor nos dois cofres e os dois abertos quando têm segundo
    /// fator; a entrada e a saída ficam no histórico de cada cofre.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/move`
    #[inline]
    pub fn move_sign_envelope(&self, id: &str, body: &SignMoveBody) -> Call<SignEnvelopeDetailDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/move",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sign/envelopes/{id}/signers/{signer_id}/copy` - reemite a cópia de um envelope concluído.
    ///
    /// O signatário recebe um link de leitura novo no e-mail do convite, e os
    /// links anteriores deixam de abrir: é o que se faz quando o link vazou ou
    /// passou do prazo de 90 dias. A primeira reemissão sai na hora; depois, o
    /// serviço limita a uma por hora e dez por signatário.
    ///
    /// - `id`: ID do envelope (Snowflake)
    /// - `signer_id`: ID do signatario (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/signers/{signer_id}/copy`
    #[inline]
    pub fn reissue_sign_copy(&self, id: &str, signer_id: &str) -> Call<SignEnvelopeDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/signers/{signer_id}/copy",
            &[&id, &signer_id],
        )
    }

    /// `POST /v1/sign/envelopes/{id}/signers/{signer_id}/remind` - reenvia o convite a quem ainda não assinou.
    ///
    /// O lembrete leva um link novo, e o anterior deixa de valer. O serviço
    /// limita a um por hora e dez por signatário.
    ///
    /// - `id`: ID do envelope (Snowflake)
    /// - `signer_id`: ID do signatario (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/signers/{signer_id}/remind`
    #[inline]
    pub fn remind_sign_signer(&self, id: &str, signer_id: &str) -> Call<SignEnvelopeDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/signers/{signer_id}/remind",
            &[&id, &signer_id],
        )
    }

    /// `POST /v1/sign/pages` - as páginas do documento como imagem, sem gravar nada.
    ///
    /// Para posicionar o selo e as rubricas no app nativo: o tamanho
    /// de cada página em pontos (a base das unidades do selo) e a imagem de até
    /// 10 delas, com o lado maior em até 1024 px. Mesmos tetos e checagens do
    /// PDF da criação de envelope. Exige `sign.send`.
    ///
    /// Rota: `POST /v1/sign/pages`
    #[inline]
    pub fn render_sign_pages(&self, meta: &SignPagesMeta, file: FilePart) -> Call<SignPagesDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/pages", &[]);
        call.set_multipart(Some(meta), file);
        call
    }

    /// `POST /v1/sign/envelopes/{id}/send` - envia um rascunho para assinatura.
    ///
    /// Gera o link de cada signatário e dispara os convites por e-mail. Na ordem
    /// `sequential` só o primeiro recebe agora; os demais, quando chegar a vez.
    ///
    /// - `id`: ID do envelope (Snowflake)
    ///
    /// Rota: `POST /v1/sign/envelopes/{id}/send`
    #[inline]
    pub fn send_sign_envelope(&self, id: &str) -> Call<SignEnvelopeDetailDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/envelopes/{id}/send",
            &[&id],
        )
    }
}

/// Rotas de `sign.forms`. Acesso: `fz.sign().forms()`.
#[derive(Debug, Clone)]
pub struct Forms(pub(crate) Ferrazio);

impl Forms {
    /// `POST /v1/sign/fields/{id}/archive` - arquiva um campo.
    ///
    /// Os formulários que já usam o campo seguem com ele; formulário que ainda
    /// não o usa não pode pôr caixa dele. Libera o nome. Exige `sign.manage`.
    ///
    /// - `id`: ID do campo (Snowflake)
    ///
    /// Rota: `POST /v1/sign/fields/{id}/archive`
    #[inline]
    pub fn archive_sign_field(&self, id: &str) -> Call<SignFieldDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/fields/{id}/archive",
            &[&id],
        )
    }

    /// `POST /v1/sign/forms/{id}/archive` - arquiva um formulário.
    ///
    /// Arquivado não muda nem cria envelope, e libera o nome. Os envelopes que
    /// ele criou não mudam. Exige `sign.manage`.
    ///
    /// - `id`: ID do formulario (Snowflake)
    ///
    /// Rota: `POST /v1/sign/forms/{id}/archive`
    #[inline]
    pub fn archive_sign_form(&self, id: &str) -> Call<SignFormDetailDto> {
        Call::json(&self.0, Method::POST, "/v1/sign/forms/{id}/archive", &[&id])
    }

    /// `POST /v1/sign/forms/{id}/envelopes` - cria um envelope com o formulário preenchido.
    ///
    /// Os valores são escritos nas caixas antes do hash e o documento segue o
    /// caminho do PDF enviado. A cadeia do envelope guarda o formulário, a
    /// versão, o SHA-256 do PDF em branco, a pessoa de cada parte e cada valor
    /// com a origem. Texto que não cabe é recusado, nunca cortado. Exige
    /// `sign.send`.
    ///
    /// - `id`: ID do formulario (Snowflake)
    ///
    /// Rota: `POST /v1/sign/forms/{id}/envelopes`
    #[inline]
    pub fn create_sign_envelope_from_form(
        &self,
        id: &str,
        body: &SignFromFormBody,
    ) -> ops::FormsCreateSignEnvelopeFromForm {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/forms/{id}/envelopes",
            &[&id],
        );
        call.set_json(body);
        ops::FormsCreateSignEnvelopeFromForm(call)
    }

    /// `POST /v1/sign/fields` - cadastra um campo de formulário.
    ///
    /// O campo diz o tipo (data, documento, CEP...), o dado do cadastro de
    /// pessoas que o preenche sozinho e as regras do valor. Exige `sign.manage`.
    ///
    /// Rota: `POST /v1/sign/fields`
    #[inline]
    pub fn create_sign_field(&self, body: &SignFieldBody) -> Call<SignFieldDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/fields", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/sign/forms` - cria um formulário sobre um PDF pronto (multipart: `meta` e `file`).
    ///
    /// O PDF em branco passa pela mesma inspeção do envelope e fica no Files com
    /// o SHA-256 gravado. Cada caixa diz a parte, o campo e o quadro na página.
    /// Exige `sign.manage`.
    ///
    /// Rota: `POST /v1/sign/forms`
    #[inline]
    pub fn create_sign_form(&self, meta: &SignFormMeta, file: FilePart) -> Call<SignFormDetailDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/forms", &[]);
        call.set_multipart(Some(meta), file);
        call
    }

    /// `GET /v1/sign/forms/{id}/document` - baixa o PDF em branco de um formulário.
    ///
    /// O serviço confere o SHA-256 antes do primeiro byte. É o que a tela
    /// mostra para pôr as caixas e para preencher.
    ///
    /// - `id`: ID do formulario (Snowflake)
    ///
    /// Rota: `GET /v1/sign/forms/{id}/document`
    #[inline]
    pub fn download_sign_form(&self, id: &str) -> Call<RawResponse> {
        Call::raw(&self.0, Method::GET, "/v1/sign/forms/{id}/document", &[&id])
    }

    /// `GET /v1/sign/forms/{id}` - abre um formulário, arquivado ou não.
    ///
    /// Vem com os campos que as caixas usam, inclusive os arquivados, para a tela
    /// montar o preenchimento sem outra chamada. Exige `sign.send`.
    ///
    /// - `id`: ID do formulario (Snowflake)
    ///
    /// Rota: `GET /v1/sign/forms/{id}`
    #[inline]
    pub fn get_sign_form(&self, id: &str) -> Call<SignFormDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/forms/{id}", &[&id])
    }

    /// `GET /v1/sign/fields` - lista os campos de formulário da organização, por cursor.
    ///
    /// Os arquivados só vêm com `archived=true`. Exige `sign.send`: quem envia
    /// preenche os campos.
    ///
    /// Rota: `GET /v1/sign/fields`
    #[inline]
    pub fn list_sign_fields(&self) -> ops::FormsListSignFields {
        ops::FormsListSignFields(Call::json(&self.0, Method::GET, "/v1/sign/fields", &[]))
    }

    /// `GET /v1/sign/forms` - lista os formulários da organização, por cursor.
    ///
    /// Os arquivados só vêm com `archived=true`. Exige `sign.send`.
    ///
    /// Rota: `GET /v1/sign/forms`
    #[inline]
    pub fn list_sign_forms(&self) -> ops::FormsListSignForms {
        ops::FormsListSignForms(Call::json(&self.0, Method::GET, "/v1/sign/forms", &[]))
    }

    /// `PUT /v1/sign/fields/{id}` - grava a versão nova de um campo.
    ///
    /// Os envelopes já criados guardam o valor e o tipo de quando foram
    /// preenchidos. Exige `sign.manage`.
    ///
    /// - `id`: ID do campo (Snowflake)
    ///
    /// Rota: `PUT /v1/sign/fields/{id}`
    #[inline]
    pub fn update_sign_field(&self, id: &str, body: &SignFieldUpdateBody) -> Call<SignFieldDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sign/fields/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/sign/forms/{id}` - grava a versão nova de um formulário.
    ///
    /// O PDF em branco não muda: outro PDF é outro formulário. Exige
    /// `sign.manage`.
    ///
    /// - `id`: ID do formulario (Snowflake)
    ///
    /// Rota: `PUT /v1/sign/forms/{id}`
    #[inline]
    pub fn update_sign_form(&self, id: &str, body: &SignFormUpdateBody) -> Call<SignFormDetailDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sign/forms/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sign.public`. Acesso: `fz.sign().public()`.
#[derive(Debug, Clone)]
pub struct Public(pub(crate) Ferrazio);

impl Public {
    /// `POST /v1/sign/public/invite/marks` - aceita as rubricas de quem assina.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Sign-Token`. As rubricas
    /// valem como uma assinatura só e entram juntas (`group: "initials"`,
    /// "Assinar rubricas"). O aceite vira um elo `marks_accepted` da cadeia, com
    /// IP e navegador. Rubrica já aceita não grava de novo. A assinatura só passa
    /// com todas aceitas. A assinatura extra (uma a uma ou em grupo) saiu em
    /// 15/10/2026: uma assinatura por pessoa.
    ///
    /// Rota: `POST /v1/sign/public/invite/marks` (pública)
    #[inline]
    pub fn accept_sign_marks(
        &self,
        body: &SignAcceptMarksBody,
        x_sign_token: &str,
    ) -> Call<SignInviteDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/invite/marks", &[]).public();
        call.set_json(body);
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/invite/icp/agent` - abre o pareamento com o agente local (A3).
    ///
    /// Na política `fz-icp-v1` com token ou cartão. O código vale
    /// dez minutos para o agente entrar; o pareamento, trinta. Abrir outro fecha
    /// o anterior.
    ///
    /// Rota: `POST /v1/sign/public/invite/icp/agent` (pública)
    #[inline]
    pub fn begin_sign_icp_agent(&self, x_sign_token: &str) -> Call<SignIcpAgentBegunDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/public/invite/icp/agent",
            &[],
        )
        .public();
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/invite/passkey` - abre a cerimônia de passkey de quem assina.
    ///
    /// Na política `fz-passkey-v1`. O desafio sai do documento,
    /// do envelope, de quem assina e de um sorteio: a asserção fica presa a este
    /// documento. As passkeys oferecidas são as da conta do e-mail **cadastrado
    /// no envelope**. A página chama `navigator.credentials.get` com `options` e
    /// manda a asserção, o `ceremony_id` e o `nonce` ao assinar.
    ///
    /// Rota: `POST /v1/sign/public/invite/passkey` (pública)
    #[inline]
    pub fn begin_sign_passkey(&self, x_sign_token: &str) -> Call<SignPasskeyStartedDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/invite/passkey", &[]).public();
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/invite/decline` - recusa o documento do convite.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Sign-Token`. A recusa fecha o
    /// envelope para todos, e o motivo entra na cadeia de eventos. Recusado não
    /// cobra.
    ///
    /// Rota: `POST /v1/sign/public/invite/decline` (pública)
    #[inline]
    pub fn decline_sign_invite(
        &self,
        body: &SignDeclineBody,
        x_sign_token: &str,
    ) -> Call<SignInviteDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/invite/decline", &[]).public();
        call.set_json(body);
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `GET /v1/sign/public/invite/document` - baixa o PDF do convite, para o signatário ler antes de assinar.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Sign-Token`. O serviço confere o
    /// SHA-256 antes do primeiro byte: o que a pessoa lê é o que ela assina.
    /// Com `?signed=true`, depois do selo, sai o documento assinado; com
    /// `?complete=true`, o completo, com o certificado no fim.
    ///
    /// Rota: `GET /v1/sign/public/invite/document` (pública)
    #[inline]
    pub fn download_sign_invite_document(
        &self,
        x_sign_token: &str,
    ) -> ops::PublicDownloadSignInviteDocument {
        let mut call =
            Call::raw(&self.0, Method::GET, "/v1/sign/public/invite/document", &[]).public();
        call.set_header("x-sign-token", x_sign_token);
        ops::PublicDownloadSignInviteDocument(call)
    }

    /// `GET /v1/sign/public/invite/package` - baixa o pacote de evidências (zip) pelo link do signatário.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Sign-Token`. Depois de o envelope
    /// concluir, o mesmo link dá a cada signatário a própria cópia do pacote.
    ///
    /// Rota: `GET /v1/sign/public/invite/package` (pública)
    #[inline]
    pub fn download_sign_invite_package(&self, x_sign_token: &str) -> Call<RawResponse> {
        let mut call =
            Call::raw(&self.0, Method::GET, "/v1/sign/public/invite/package", &[]).public();
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/invite/icp/agent/status` - o pareamento com o agente, como a página acompanha.
    ///
    /// A página de quem assina consulta o pareamento aberto por este convite
    /// : se o agente já entrou, os certificados que ele ofereceu e,
    /// depois do pedido, a assinatura devolvida. Pareamento de outro convite
    /// responde como inexistente.
    ///
    /// Rota: `POST /v1/sign/public/invite/icp/agent/status` (pública)
    #[inline]
    pub fn get_sign_icp_agent(
        &self,
        body: &SignIcpAgentStatusBody,
        x_sign_token: &str,
    ) -> Call<SignIcpAgentStateDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/public/invite/icp/agent/status",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `GET /v1/sign/public/days` - lista os registros do dia do Assinador.
    ///
    /// Aberta. Depois que cada dia (UTC) termina, o serviço junta o SHA-256 de
    /// todos os manifestos selados nele numa árvore de Merkle, sela a raiz com a
    /// chave de selo, liga o registro ao do dia anterior e manda ancorar. Um
    /// manifesto daquele dia que não está na árvore não é do registro. Quem tem
    /// um pacote compara o SHA-256 do `dia.json` com o `statement_sha256` daqui;
    /// salva em arquivo, esta resposta é o que o `sign_verify` --dias` lê. A
    /// página segue o contrato único de paginação.
    ///
    /// Rota: `GET /v1/sign/public/days` (pública)
    #[inline]
    pub fn list_sign_days(&self) -> ops::PublicListSignDays {
        ops::PublicListSignDays(
            Call::json(&self.0, Method::GET, "/v1/sign/public/days", &[]).public(),
        )
    }

    /// `GET /v1/sign/public/keys` - lista as chaves públicas de selo, em forma de JWKS.
    ///
    /// Aberta. Traz todas as chaves Ed25519 que já selaram um pacote, inclusive
    /// as aposentadas, para o verificador de fora conferir um manifesto antigo
    /// contra a chave que o selou. Chave declarada comprometida sai de `keys` e
    /// vem em `compromised`, com a data a partir da qual não vale.
    ///
    /// Rota: `GET /v1/sign/public/keys` (pública)
    #[inline]
    pub fn list_sign_seal_keys(&self) -> Call<SignSealKeysDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/public/keys", &[]).public()
    }

    /// `POST /v1/sign/public/agent/next` - o que o agente tem a assinar agora.
    ///
    /// O agente consulta em intervalo, com recuo e variação. A resposta traz o
    /// passo do pareamento e, só depois que a página pediu, os atributos a
    /// assinar. Pareamento acabado responde como rota inexistente, e o agente
    /// encerra.
    ///
    /// Rota: `POST /v1/sign/public/agent/next` (pública)
    #[inline]
    pub fn next_sign_agent_job(&self, x_sign_agent_token: &str) -> Call<SignAgentJobDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/agent/next", &[]).public();
        call.set_header("x-sign-agent-token", x_sign_agent_token);
        call
    }

    /// `POST /v1/sign/public/agent/certificates` - o agente oferece os certificados que achou.
    ///
    /// Chamado pelo agente local com o token do pareamento no cabeçalho, nunca
    /// pela página. Sem token válido responde como rota inexistente. Os
    /// certificados são públicos; a chave fica no token ou cartão.
    ///
    /// Rota: `POST /v1/sign/public/agent/certificates` (pública)
    #[inline]
    pub fn offer_sign_agent_certificates(
        &self,
        body: &SignAgentCertificatesBody,
        x_sign_agent_token: &str,
    ) -> Call<SignAgentAckDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/public/agent/certificates",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-sign-agent-token", x_sign_agent_token);
        call
    }

    /// `POST /v1/sign/public/invite/open` - abre o convite do signatário pelo token do cabeçalho.
    ///
    /// Sem sessão: quem prova o direito é o token do link, mandado no cabeçalho
    /// `X-Sign-Token` e nunca no caminho nem na query. A primeira abertura vira
    /// evento na cadeia do envelope, com o IP e o navegador de quem abriu. É
    /// `POST` porque registra esse evento. Todo desfecho negativo é `404`.
    ///
    /// Rota: `POST /v1/sign/public/invite/open` (pública)
    #[inline]
    pub fn open_sign_invite(&self, x_sign_token: &str) -> Call<SignInviteDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/invite/open", &[]).public();
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/agent/pair` - o agente local entra com o código da página.
    ///
    /// Rota do agente, sem token de convite: o código de doze
    /// caracteres é a credencial, e o teto por origem é o mais baixo do produto.
    ///
    /// Rota: `POST /v1/sign/public/agent/pair` (pública)
    #[inline]
    pub fn pair_sign_agent(&self, body: &SignAgentPairBody) -> Call<SignAgentPairedDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/agent/pair", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/sign/public/invite/icp/prepare` - prepara a assinatura com certificado ICP-Brasil.
    ///
    /// Na política `fz-icp-v1`. A página manda o certificado e as ACs
    /// que leu do arquivo A1, nunca a chave. O serviço fecha o caminho até a raiz
    /// da ICP-Brasil, confere revogação e o CPF esperado, monta a revisão do PDF
    /// com o campo de assinatura e devolve os atributos que a chave assina no
    /// navegador. A assinatura volta em `icp` ao assinar.
    ///
    /// Rota: `POST /v1/sign/public/invite/icp/prepare` (pública)
    #[inline]
    pub fn prepare_sign_icp(
        &self,
        body: &SignIcpPrepareBody,
        x_sign_token: &str,
    ) -> Call<SignIcpPreparedDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/public/invite/icp/prepare",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/mail/opened` - a imagem de 1 pixel de um e-mail do
    /// Assinador carregou. Quem chama é a rota da imagem no
    /// front, que devolve o pixel sem esperar a resposta.
    ///
    /// Aberta, e sempre `204`: marca que não existe, torta, repetida ou de
    /// envelope fechado não se distingue do acerto, e falha do serviço também
    /// não (a abertura é indício, e perder uma não muda nada além de um reenvio
    /// automático a mais).
    ///
    /// Rota: `POST /v1/sign/public/mail/opened` (pública)
    #[inline]
    pub fn record_sign_mail_open(&self, body: &SignMailOpenBody) -> Call<()> {
        let mut call =
            Call::empty(&self.0, Method::POST, "/v1/sign/public/mail/opened", &[]).public();
        call.set_json(body);
        call
    }

    /// `GET /v1/sign/public/invite/pages` - as páginas do documento do convite como imagem.
    ///
    /// O par público de `POST /v1/sign/pages`: quem assina pelo link posiciona
    /// o próprio selo e as rubricas no app nativo. Sem sessão, pelo token do
    /// cabeçalho `X-Sign-Token`; o documento é o original do convite, com as
    /// mesmas recusas de `GET /v1/sign/public/invite/document`. Devolve o
    /// tamanho de cada página em pontos e a imagem de até 10 delas a partir de
    /// `first`, com o lado maior em até 1024 px.
    ///
    /// Rota: `GET /v1/sign/public/invite/pages` (pública)
    #[inline]
    pub fn render_sign_invite_pages(&self, x_sign_token: &str) -> ops::PublicRenderSignInvitePages {
        let mut call =
            Call::json(&self.0, Method::GET, "/v1/sign/public/invite/pages", &[]).public();
        call.set_header("x-sign-token", x_sign_token);
        ops::PublicRenderSignInvitePages(call)
    }

    /// `POST /v1/sign/public/invite/code` - manda o código de confirmação ao e-mail do signatário.
    ///
    /// O código de 6 dígitos vai ao e-mail **cadastrado no envelope**: a chamada
    /// não aceita endereço.
    ///
    /// Rota: `POST /v1/sign/public/invite/code` (pública)
    #[inline]
    pub fn request_sign_code(&self, x_sign_token: &str) -> Call<SignCodeSentDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/invite/code", &[]).public();
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/verify` - pede a cópia de um envelope pelo código do
    /// relatório e pelo e-mail de um signatário.
    ///
    /// Aberta, e sempre `200` com o mesmo aviso: código que não existe, e-mail
    /// que não é do envelope, corpo torto e falha do serviço não se distinguem
    /// do acerto, nem pelo tempo (a resposta espera
    /// `SIGN_COPY_RESPONSE_FLOOR`). No acerto, a cópia sai por e-mail ao
    /// endereço do signatário. Nada do envelope volta por aqui.
    ///
    /// Rota: `POST /v1/sign/public/verify` (pública)
    #[inline]
    pub fn request_sign_copy(&self, body: &SignCopyRequestBody) -> Call<SignCopyRequestedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/public/verify", &[]).public();
        call.set_json(body);
        call
    }

    /// `POST /v1/sign/public/invite/icp/agent/request` - pede ao agente a assinatura de uma preparação.
    ///
    /// Com o certificado escolhido e a preparação feita, a página entrega ao
    /// agente os atributos assinados a conferir. O agente confere
    /// que eles são daquele documento e daquele certificado antes de pedir o PIN.
    ///
    /// Rota: `POST /v1/sign/public/invite/icp/agent/request` (pública)
    #[inline]
    pub fn request_sign_icp_agent_signature(
        &self,
        body: &SignIcpAgentRequestBody,
        x_sign_token: &str,
    ) -> Call<SignIcpAgentStateDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/public/invite/icp/agent/request",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-sign-token", x_sign_token);
        call
    }

    /// `POST /v1/sign/public/agent/signature` - o agente devolve a assinatura do pedido.
    ///
    /// A assinatura feita no token ou cartão volta ao serviço, que a confere
    /// contra o certificado e a preparação antes de entregá-la à página; quem
    /// conclui é a página, com o token do convite. Assinatura que não confere é
    /// recusada.
    ///
    /// Rota: `POST /v1/sign/public/agent/signature` (pública)
    #[inline]
    pub fn submit_sign_agent_signature(
        &self,
        body: &SignAgentSignatureBody,
        x_sign_agent_token: &str,
    ) -> Call<SignAgentAckDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/public/agent/signature",
            &[],
        )
        .public();
        call.set_json(body);
        call.set_header("x-sign-agent-token", x_sign_agent_token);
        call
    }

    /// `POST /v1/sign/public/invite/sign` - assina o documento do convite.
    ///
    /// Sem sessão, pelo token do cabeçalho `X-Sign-Token`. A pessoa digita o
    /// nome, aceita o termo na versão que a página mostrou e, na política com
    /// código, informa o CPF e o código recebido por e-mail; na política com
    /// passkey, manda a asserção em `passkey`; na política ICP-Brasil, a
    /// preparação e a assinatura em `icp`. O IP e o navegador
    /// entram na evidência. Cinco códigos errados invalidam o código. Quando quem
    /// enviou posicionou o selo desta pessoa, ela confirma o lugar ou manda outro
    /// em `stamp`.
    ///
    /// Rota: `POST /v1/sign/public/invite/sign` (pública)
    #[inline]
    pub fn submit_sign_signature(
        &self,
        body: &SignSignatureBody,
        x_sign_token: &str,
    ) -> Call<SignInviteDto> {
        let mut call =
            Call::json(&self.0, Method::POST, "/v1/sign/public/invite/sign", &[]).public();
        call.set_json(body);
        call.set_header("x-sign-token", x_sign_token);
        call
    }
}

/// Rotas de `sign.received`. Acesso: `fz.sign().received()`.
#[derive(Debug, Clone)]
pub struct Received(pub(crate) Ferrazio);

impl Received {
    /// `GET /v1/sign/received/{id}/document` - baixa o documento recebido, original ou assinado.
    ///
    /// O serviço confere o SHA-256 antes do primeiro byte e grava o download na
    /// trilha de auditoria da organização que recebeu.
    ///
    /// - `id`: ID da copia recebida (Snowflake)
    ///
    /// Rota: `GET /v1/sign/received/{id}/document`
    #[inline]
    pub fn download_sign_received_document(
        &self,
        id: &str,
    ) -> ops::ReceivedDownloadSignReceivedDocument {
        ops::ReceivedDownloadSignReceivedDocument(Call::raw(
            &self.0,
            Method::GET,
            "/v1/sign/received/{id}/document",
            &[&id],
        ))
    }

    /// `GET /v1/sign/received/{id}/package` - baixa o pacote de evidências do documento recebido.
    ///
    /// O mesmo pacote que a organização que enviou baixa: confere sozinho, sem
    /// depender da plataforma.
    ///
    /// - `id`: ID da copia recebida (Snowflake)
    ///
    /// Rota: `GET /v1/sign/received/{id}/package`
    #[inline]
    pub fn download_sign_received_package(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/sign/received/{id}/package",
            &[&id],
        )
    }

    /// `GET /v1/sign/received/{id}` - abre um documento recebido.
    ///
    /// Só leitura: o envelope continua sendo da organização que enviou, e nenhuma
    /// rota cancela, lembra, reemite ou descarta pela cópia.
    ///
    /// - `id`: ID da copia recebida (Snowflake)
    ///
    /// Rota: `GET /v1/sign/received/{id}`
    #[inline]
    pub fn get_sign_received(&self, id: &str) -> Call<SignReceivedDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/received/{id}", &[&id])
    }

    /// `POST /v1/sign/received` - guarda na organização da sessão o documento que a pessoa assinou para outra organização.
    ///
    /// Quem assinou com conta na Ferrazio passa a ver o envelope concluído entre
    /// os recebidos da organização, só para ler e baixar. O token vem no
    /// cabeçalho `X-Sign-Token`, nunca no corpo nem na URL, e o serviço confere
    /// que a conta da sessão entra com o e-mail do convite: um link encaminhado
    /// não guarda nada.
    ///
    /// Rota: `POST /v1/sign/received`
    #[inline]
    pub fn keep_sign_received(&self, x_sign_token: &str) -> ops::ReceivedKeepSignReceived {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/received", &[]);
        call.set_header("x-sign-token", x_sign_token);
        ops::ReceivedKeepSignReceived(call)
    }

    /// `GET /v1/sign/received` - lista os documentos que a organização recebeu de outras para assinar.
    ///
    /// Quem tem `sign.manage` vê todos os da organização; os demais, só os que
    /// guardaram. A página segue o contrato único de paginação.
    ///
    /// Rota: `GET /v1/sign/received`
    #[inline]
    pub fn list_sign_received(&self) -> ops::ReceivedListSignReceived {
        ops::ReceivedListSignReceived(Call::json(&self.0, Method::GET, "/v1/sign/received", &[]))
    }
}

/// Rotas de `sign.settings`. Acesso: `fz.sign().settings()`.
#[derive(Debug, Clone)]
pub struct Settings(pub(crate) Ferrazio);

impl Settings {
    /// `GET /v1/sign/settings` - lê os ajustes do Assinador da organização.
    ///
    /// Política padrão, prazo de validade, tempo de guarda e nome de quem envia.
    /// Organização que nunca mexeu recebe os padrões do serviço.
    ///
    /// Rota: `GET /v1/sign/settings`
    #[inline]
    pub fn get_sign_settings(&self) -> Call<SignSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/settings", &[])
    }

    /// `PUT /v1/sign/settings` - grava os ajustes do Assinador da organização.
    ///
    /// Vale para os envelopes criados dali em diante: o que já foi enviado
    /// mantém a política e o prazo com que nasceu. Exige `sign.manage`.
    ///
    /// Rota: `PUT /v1/sign/settings`
    #[inline]
    pub fn update_sign_settings(&self, body: &SignSettingsBody) -> Call<SignSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sign/settings", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sign.templates`. Acesso: `fz.sign().templates()`.
#[derive(Debug, Clone)]
pub struct Templates(pub(crate) Ferrazio);

impl Templates {
    /// `POST /v1/sign/templates/{id}/archive` - arquiva um modelo.
    ///
    /// Arquivado não muda nem gera documento, e libera o nome. Os envelopes que
    /// ele já gerou não mudam. Exige `sign.manage`.
    ///
    /// - `id`: ID do modelo (Snowflake)
    ///
    /// Rota: `POST /v1/sign/templates/{id}/archive`
    #[inline]
    pub fn archive_sign_template(&self, id: &str) -> Call<SignTemplateDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/sign/templates/{id}/archive",
            &[&id],
        )
    }

    /// `POST /v1/sign/templates` - cria um modelo de documento.
    ///
    /// Toda lacuna `{{chave}}` do título e do texto precisa de campo, e todo
    /// campo precisa de lugar. O modelo volta normalizado: o que a tela mostra é
    /// o que vai ao documento. Exige `sign.manage`.
    ///
    /// Rota: `POST /v1/sign/templates`
    #[inline]
    pub fn create_sign_template(&self, body: &SignTemplateBody) -> Call<SignTemplateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/templates", &[]);
        call.set_json(body);
        call
    }

    /// `GET /v1/sign/templates/{id}` - abre um modelo, arquivado ou não.
    ///
    /// Devolve a versão atual com os campos e o PDF de base. Modelo de outra
    /// organização responde como inexistente.
    ///
    /// - `id`: ID do modelo (Snowflake)
    ///
    /// Rota: `GET /v1/sign/templates/{id}`
    #[inline]
    pub fn get_sign_template(&self, id: &str) -> Call<SignTemplateDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/templates/{id}", &[&id])
    }

    /// `GET /v1/sign/templates` - lista os modelos de documento da organização, por cursor.
    ///
    /// Os arquivados só vêm com `archived=true`. Exige `sign.send`: quem envia
    /// escolhe o modelo.
    ///
    /// Rota: `GET /v1/sign/templates`
    #[inline]
    pub fn list_sign_templates(&self) -> ops::TemplatesListSignTemplates {
        ops::TemplatesListSignTemplates(Call::json(&self.0, Method::GET, "/v1/sign/templates", &[]))
    }

    /// `POST /v1/sign/templates/{id}/preview` - o PDF que um modelo gera, sem gravar nada.
    ///
    /// Lacuna sem valor aparece como `[rótulo]`. Com os mesmos valores, as
    /// mesmas pessoas e no mesmo dia, os bytes são os do envelope.
    ///
    /// - `id`: ID do modelo (Snowflake)
    ///
    /// Rota: `POST /v1/sign/templates/{id}/preview`
    #[inline]
    pub fn preview_sign_template(
        &self,
        id: &str,
        body: &SignTemplatePreviewBody,
    ) -> Call<RawResponse> {
        let mut call = Call::raw(
            &self.0,
            Method::POST,
            "/v1/sign/templates/{id}/preview",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/sign/templates/preview` - o PDF do modelo que está no editor, sem gravar.
    ///
    /// Confere o modelo como a gravação confere: o que passa aqui grava. Exige
    /// `sign.manage`.
    ///
    /// Rota: `POST /v1/sign/templates/preview`
    #[inline]
    pub fn preview_sign_template_draft(
        &self,
        body: &SignTemplateDraftPreviewBody,
    ) -> Call<RawResponse> {
        let mut call = Call::raw(&self.0, Method::POST, "/v1/sign/templates/preview", &[]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/sign/templates/{id}` - grava a versão nova de um modelo.
    ///
    /// A versão anterior fica no histórico: os envelopes que ela gerou continuam
    /// apontando para o texto exato de que saíram. Exige `sign.manage`.
    ///
    /// - `id`: ID do modelo (Snowflake)
    ///
    /// Rota: `PUT /v1/sign/templates/{id}`
    #[inline]
    pub fn update_sign_template(
        &self,
        id: &str,
        body: &SignTemplateUpdateBody,
    ) -> Call<SignTemplateDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sign/templates/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `sign.vaults`. Acesso: `fz.sign().vaults()`.
#[derive(Debug, Clone)]
pub struct Vaults(pub(crate) Ferrazio);

impl Vaults {
    /// `POST /v1/sign/vaults` - cria um cofre de envelopes.
    ///
    /// Com `require_mfa`, o código do autenticador vem junto: prova que quem
    /// liga o segundo fator tem o autenticador, e a resposta já traz a abertura.
    ///
    /// Rota: `POST /v1/sign/vaults`
    #[inline]
    pub fn create_sign_vault(&self, body: &SignVaultBody) -> Call<SignVaultSavedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/vaults", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/sign/imports/{id}` - apaga um documento importado.
    ///
    /// Só quem administra o cofre apaga; sai também o arquivo do Files.
    ///
    /// - `id`: ID do documento importado (Snowflake)
    ///
    /// Rota: `DELETE /v1/sign/imports/{id}`
    #[inline]
    pub fn delete_sign_import(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/sign/imports/{id}", &[&id])
    }

    /// `DELETE /v1/sign/vaults/{id}` - apaga um cofre vazio.
    ///
    /// Só administrador apaga; o cofre padrão e cofre com envelope são recusados
    /// (`sign_vault_default`, `sign_vault_not_empty`).
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `DELETE /v1/sign/vaults/{id}`
    #[inline]
    pub fn delete_sign_vault(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/sign/vaults/{id}", &[&id])
    }

    /// `GET /v1/sign/imports/{id}/document` - baixa o PDF de um documento importado.
    ///
    /// O serviço confere o SHA-256 da entrada antes do primeiro byte, e o
    /// download fica na trilha de auditoria.
    ///
    /// - `id`: ID do documento importado (Snowflake)
    ///
    /// Rota: `GET /v1/sign/imports/{id}/document`
    #[inline]
    pub fn download_sign_import(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/sign/imports/{id}/document",
            &[&id],
        )
    }

    /// `GET /v1/sign/imports/{id}` - abre um documento importado.
    ///
    /// O que foi declarado na entrada (título, partes, data, observação) e o
    /// SHA-256 do arquivo. Exige `sign.read` e a pessoa na lista do cofre; cofre
    /// com código do autenticador pede o cofre aberto.
    ///
    /// - `id`: ID do documento importado (Snowflake)
    ///
    /// Rota: `GET /v1/sign/imports/{id}`
    #[inline]
    pub fn get_sign_import(&self, id: &str) -> Call<SignImportDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/imports/{id}", &[&id])
    }

    /// `GET /v1/sign/vaults/{id}` - abre o cadastro de um cofre.
    ///
    /// Traz a lista de acesso com o nome de cada sujeito e o histórico do cofre.
    /// Cofre com segundo fator trancado responde `412 sign_vault_locked`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `GET /v1/sign/vaults/{id}`
    #[inline]
    pub fn get_sign_vault(&self, id: &str) -> Call<SignVaultDetailDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/vaults/{id}", &[&id])
    }

    /// `POST /v1/sign/imports` - guarda num cofre um contrato já assinado fora da plataforma (multipart: `meta` e `file`).
    ///
    /// Serve ao papel escaneado e ao PDF assinado em outra ferramenta. Não vira
    /// envelope: não tem signatário, cadeia nem selo. O PDF passa pelo antivírus
    /// e o SHA-256 dele fica gravado; todo download confere o arquivo contra ele.
    /// O mesmo arquivo entra uma vez por organização. Pede poder criar no cofre
    /// (editor, ou o público `organization` para quem só vê o que cria).
    ///
    /// Rota: `POST /v1/sign/imports`
    #[inline]
    pub fn import_sign_document(
        &self,
        meta: &SignImportMeta,
        file: FilePart,
    ) -> ops::VaultsImportSignDocument {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/imports", &[]);
        call.set_multipart(Some(meta), file);
        ops::VaultsImportSignDocument(call)
    }

    /// `GET /v1/sign/imports` - lista os documentos importados dos cofres que a pessoa vê, por cursor.
    ///
    /// Nos cofres em que a pessoa vê só o que criou, entram só os que ela
    /// importou. Repita com `page_token = next_page_token` até ele voltar vazio.
    ///
    /// Rota: `GET /v1/sign/imports`
    #[inline]
    pub fn list_sign_imports(&self) -> ops::VaultsListSignImports {
        ops::VaultsListSignImports(Call::json(&self.0, Method::GET, "/v1/sign/imports", &[]))
    }

    /// `GET /v1/sign/vaults` - os cofres de envelopes que a pessoa vê.
    ///
    /// O cofre padrão ("Contratos") nasce no primeiro uso. Cofre com segundo
    /// fator sem abertura em vigor vem com `locked`; cofre de público `members`
    /// em que a pessoa não está não vem.
    ///
    /// Rota: `GET /v1/sign/vaults`
    #[inline]
    pub fn list_sign_vaults(&self) -> Call<SignVaultsDto> {
        Call::json(&self.0, Method::GET, "/v1/sign/vaults", &[])
    }

    /// `POST /v1/sign/vaults/{id}/lock` - tranca de novo um cofre aberto.
    ///
    /// Encerra a abertura da pessoa naquele cofre antes dos 15 minutos; o
    /// bilhete segue valendo para os outros cofres abertos com ele.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `POST /v1/sign/vaults/{id}/lock`
    #[inline]
    pub fn lock_sign_vault(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::POST, "/v1/sign/vaults/{id}/lock", &[&id])
    }

    /// `POST /v1/sign/imports/{id}/move` - leva o documento importado para outro cofre.
    ///
    /// Pede papel de editor nos dois cofres. O arquivo e o SHA-256 não mudam;
    /// a mudança fica no rastro do cofre e na auditoria.
    ///
    /// - `id`: ID do documento importado (Snowflake)
    ///
    /// Rota: `POST /v1/sign/imports/{id}/move`
    #[inline]
    pub fn move_sign_import(&self, id: &str, body: &SignMoveBody) -> Call<SignImportDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/imports/{id}/move", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/sign/vaults/{id}/members` - inclui uma pessoa, grupo, time ou unidade, ou troca o papel.
    ///
    /// Só administrador muda a lista; o cofre nunca fica sem uma pessoa
    /// administradora (`sign_vault_last_admin`).
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `PUT /v1/sign/vaults/{id}/members`
    #[inline]
    pub fn put_sign_vault_member(
        &self,
        id: &str,
        body: &SignVaultMemberBody,
    ) -> Call<SignVaultDetailDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sign/vaults/{id}/members", &[&id]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/sign/vaults/{id}/members/{kind}/{subject_id}` - retira um sujeito da lista.
    ///
    /// Só administrador muda a lista; tirar a última pessoa administradora é
    /// recusado (`sign_vault_last_admin`).
    ///
    /// - `id`: ID do cofre (Snowflake)
    /// - `kind`: member, group, team ou unit
    /// - `subject_id`: ID do sujeito (Snowflake)
    ///
    /// Rota: `DELETE /v1/sign/vaults/{id}/members/{kind}/{subject_id}`
    #[inline]
    pub fn remove_sign_vault_member(
        &self,
        id: &str,
        kind: &str,
        subject_id: &str,
    ) -> Call<SignVaultDetailDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/sign/vaults/{id}/members/{kind}/{subject_id}",
            &[&id, &kind, &subject_id],
        )
    }

    /// `GET /v1/sign/vaults/audiences` - unidades, grupos e times para a lista de um cofre.
    ///
    /// Busca por nome dentro da organização, com a contagem de pessoas de cada
    /// um; as pessoas vêm de `/v1/members/detailed`.
    ///
    /// Rota: `GET /v1/sign/vaults/audiences`
    #[inline]
    pub fn search_sign_vault_audiences(&self) -> ops::VaultsSearchSignVaultAudiences {
        ops::VaultsSearchSignVaultAudiences(Call::json(
            &self.0,
            Method::GET,
            "/v1/sign/vaults/audiences",
            &[],
        ))
    }

    /// `POST /v1/sign/vaults/{id}/unlock` - abre um cofre com o código do autenticador.
    ///
    /// O bilhete da resposta vai de volta no cabeçalho `X-Sign-Vault-Ticket` em
    /// toda rota do Assinador; o mesmo bilhete abre vários cofres.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `POST /v1/sign/vaults/{id}/unlock`
    #[inline]
    pub fn unlock_sign_vault(
        &self,
        id: &str,
        body: &SignVaultUnlockBody,
    ) -> Call<SignVaultOpeningDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/sign/vaults/{id}/unlock", &[&id]);
        call.set_json(body);
        call
    }

    /// `PUT /v1/sign/vaults/{id}` - ajusta nome, descrição, público e segundo fator.
    ///
    /// Ligar o segundo fator pede o código; desligar encerra as aberturas.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `PUT /v1/sign/vaults/{id}`
    #[inline]
    pub fn update_sign_vault(&self, id: &str, body: &SignVaultBody) -> Call<SignVaultSavedDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/sign/vaults/{id}", &[&id]);
        call.set_json(body);
        call
    }
}
