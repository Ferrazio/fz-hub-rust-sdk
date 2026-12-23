//! Tipos do módulo `fiscal`.
// Gerado por scripts/generate.ts. Não edite.

use crate::types::{Nullable, Secret, string_enum, tagged_union};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// Status do autorizador (resposta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthorizerStatusDto {
    /// Momento da consulta (RFC3339).
    pub checked_at: DateTime<Utc>,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
    /// `true` se o serviço está operacional (`status_code == 107`).
    pub operational: bool,
    /// `cStat` retornado pela SEFAZ (107 = serviço em operação).
    pub status_code: i32,
    /// `xMotivo`.
    pub status_reason: String,
    /// UF consultada.
    pub uf: String,
}

/// Corpo de `POST /v1/fiscal/documents/{id}/cancel`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelDocumentBody {
    /// Justificativa do cancelamento (15..=255 chars - regra do evento).
    pub justification: String,
}

impl CancelDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(justification: impl Into<String>) -> Self {
        Self {
            justification: justification.into(),
        }
    }
}

/// Corpo de `POST /v1/fiscal/service-invoices/{id}/cancel`: cancela uma NFS-e
/// autorizada pelo evento `e101101` do Sefin Nacional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelServiceInvoiceBody {
    /// Justificativa (`xMotivo`), de 15 a 255 caracteres.
    pub motive: String,
    /// Motivo (`cMotivo`): `1` erro na emissão, `2` serviço não prestado,
    /// `9` outros.
    pub reason: i32,
}

impl CancelServiceInvoiceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(motive: impl Into<String>, reason: i32) -> Self {
        Self {
            motive: motive.into(),
            reason,
        }
    }
}

/// Certificado A1 (resposta - só metadados, nunca o material privado).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CertificateDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// CNPJ do emitente dono.
    pub emitter_cnpj: String,
    /// Fingerprint SHA-256 do certificado.
    pub fingerprint_sha256: String,
    /// Snowflake do certificado.
    pub id: String,
    /// Fim da validade (RFC3339) - dispara alerta de expiração.
    pub not_after: String,
    /// Início da validade (RFC3339).
    pub not_before: String,
    /// CN do titular (subject).
    pub subject: String,
}

/// Ligação de emitente a certificado do Cofre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CertificateLinkDto {
    /// A cópia que assina, quando há (só metadados).
    pub certificate: Option<CertificateDto>,
    /// Última conferência no Cofre (RFC3339); `null` antes da primeira.
    pub checked_at: Option<DateTime<Utc>>,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// CNPJ do emitente.
    pub emitter_cnpj: String,
    /// Apelido do arquivo no cofre.
    pub file_name: String,
    /// Snowflake da ligação.
    pub id: String,
    /// Motivo canônico da situação: `vault_not_authorized`,
    /// `vault_ref_not_found`, `certificate_invalid`, `certificate_not_emitter`,
    /// `certificate_expired`, `certificate_not_yet_valid`, `vault_not_checked`.
    /// Vazio quando ativa.
    pub reason: String,
    /// `pending` (o admin do cofre ainda não autorizou o Fiscal), `active` (a
    /// cópia assina) ou `failed` (o arquivo não serve ou sumiu).
    pub status: FiscalCertificateLinkStatus,
    /// Snowflake do cofre.
    pub vault_id: String,
    /// Versão do arquivo conferida por último: a copiada (ativa) ou a recusada
    /// pelo crivo (`failed` com motivo `certificate_*`, a cópia anterior
    /// seguindo); 0 enquanto nenhuma.
    pub vault_version: i32,
}

/// Lista paginada de ligações (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CertificateLinksListDto {
    /// Ligações da página.
    pub items: Vec<CertificateLinkDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for CertificateLinksListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CertificateLinksListDto {
    type Item = CertificateLinkDto;
    fn into_items(self) -> Vec<CertificateLinkDto> {
        self.items
    }
}

/// Lista paginada de certificados (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CertificatesListDto {
    /// Certificados da página.
    pub items: Vec<CertificateDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for CertificatesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for CertificatesListDto {
    type Item = CertificateDto;
    fn into_items(self) -> Vec<CertificateDto> {
        self.items
    }
}

/// Corpo de `POST /v1/fiscal/documents/{id}/correction` (CC-e).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CorrectDocumentBody {
    /// Texto da correção (15..=1000 chars). O `xCondUso` legal é acrescentado
    /// pelo motor.
    pub correction_text: String,
}

impl CorrectDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(correction_text: impl Into<String>) -> Self {
        Self {
            correction_text: correction_text.into(),
        }
    }
}

/// Corpo de `POST /v1/fiscal/xml-packages`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateXmlPackageBody {
    /// Mês (`AAAA-MM`). Mês futuro é recusado.
    pub month: String,
}

impl CreateXmlPackageBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(month: impl Into<String>) -> Self {
        Self {
            month: month.into(),
        }
    }
}

/// Confirmação do cadastro de CSC (sem o segredo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CscInfoDto {
    /// idCSC cadastrado.
    pub csc_id: i32,
    /// CNPJ do emitente.
    pub emitter_cnpj: String,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
}

/// Situação do CSC - **sem** o segredo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CscStatusDto {
    /// `false` = nunca cadastrado (NFC-e não emite neste ambiente).
    pub configured: bool,
    /// idCSC cadastrado; `0` quando não configurado.
    pub csc_id: i32,
    /// CNPJ consultado.
    pub emitter_cnpj: String,
    /// Ambiente consultado.
    pub environment: String,
}

/// Documento de interesse recebido do AN (resposta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeDocumentDto {
    /// Chave de acesso (`chNFe`; quando presente).
    pub access_key: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
    /// Documento completo (`procNFe`) que este resumo passou a apontar depois
    /// do download por chave. Vazio enquanto não houver.
    ///
    /// É por ele - e nunca pelo tamanho da lista de itens - que a conferência
    /// sabe onde estão os `<det>`: o resumo do Ambiente Nacional não carrega
    /// item por layout, e "nota sem itens" seria indistinguível de "itens ainda
    /// não baixados".
    pub full_document_id: String,
    /// Snowflake do documento.
    pub id: String,
    /// `dhEmi` (RFC3339; `null` quando ausente).
    pub issued_at: Option<DateTime<Utc>>,
    /// Manifestação registrada (`confirmation`..`not_performed`; vazio = ainda não).
    pub manifestation: String,
    /// Protocolo da manifestação (vazio = ainda não manifestado).
    pub manifestation_protocol: String,
    /// NSU do documento no AN.
    #[serde(with = "crate::wire::exact")]
    pub nsu: i64,
    /// CNPJ interessado (emitente do tenant).
    pub recipient_cnpj: String,
    /// Identificador de schema do AN (ex.: `resNFe_v1.01.xsd`, `procNFe_v4.00.xsd`).
    pub schema_id: String,
    /// CNPJ/CPF do emitente terceiro.
    pub supplier_doc: String,
    /// Razão social do emitente terceiro.
    pub supplier_name: String,
    /// `vNF` (decimal string; vazio para resumos de evento).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub total_amount: Option<Decimal>,
}

/// Documento recebido + o XML byte-a-byte (download/conferência).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeDocumentWithXmlDto {
    /// Chave de acesso (`chNFe`; quando presente).
    pub access_key: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
    /// Documento completo (`procNFe`) que este resumo passou a apontar depois
    /// do download por chave. Vazio enquanto não houver.
    ///
    /// É por ele - e nunca pelo tamanho da lista de itens - que a conferência
    /// sabe onde estão os `<det>`: o resumo do Ambiente Nacional não carrega
    /// item por layout, e "nota sem itens" seria indistinguível de "itens ainda
    /// não baixados".
    pub full_document_id: String,
    /// Snowflake do documento.
    pub id: String,
    /// `dhEmi` (RFC3339; `null` quando ausente).
    pub issued_at: Option<DateTime<Utc>>,
    /// Manifestação registrada (`confirmation`..`not_performed`; vazio = ainda não).
    pub manifestation: String,
    /// Protocolo da manifestação (vazio = ainda não manifestado).
    pub manifestation_protocol: String,
    /// NSU do documento no AN.
    #[serde(with = "crate::wire::exact")]
    pub nsu: i64,
    /// CNPJ interessado (emitente do tenant).
    pub recipient_cnpj: String,
    /// Identificador de schema do AN (ex.: `resNFe_v1.01.xsd`, `procNFe_v4.00.xsd`).
    pub schema_id: String,
    /// CNPJ/CPF do emitente terceiro.
    pub supplier_doc: String,
    /// Razão social do emitente terceiro.
    pub supplier_name: String,
    /// `vNF` (decimal string; vazio para resumos de evento).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub total_amount: Option<Decimal>,
    /// XML byte-a-byte como recebido do AN, codificado em **base64 padrão**.
    pub xml_base64: String,
}

/// Lista paginada de documentos recebidos (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeDocumentsListDto {
    /// Documentos da página (mais recente primeiro).
    pub items: Vec<DfeDocumentDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for DfeDocumentsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for DfeDocumentsListDto {
    type Item = DfeDocumentDto;
    fn into_items(self) -> Vec<DfeDocumentDto> {
        self.items
    }
}

/// Resposta de `POST /v1/fiscal/dfe/documents/{id}/download`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeDownloadDto {
    /// O documento **completo** (`procNFe`), já com os itens gravados.
    ///
    /// Pode ser outro `id` - o resumo e o documento completo são duas linhas,
    /// porque o Ambiente Nacional entrega os dois com NSU próprio e o XML é
    /// guardado byte-a-byte.
    pub document: DfeDocumentDto,
    /// `true` quando esta chamada foi a que trouxe o documento; `false` quando
    /// ele já estava aqui (chamada repetida, ou a distribuição o trouxe antes).
    ///
    /// Nos dois casos `document` é o mesmo: o campo existe para a tela não
    /// anunciar "baixado agora" sobre o que já estava baixado.
    pub downloaded: bool,
}

/// Um item (`<det>`) do documento recebido - o que o **fornecedor** declarou.
///
/// Nada aqui é o cadastro do tenant: `supplier_code` é o `cProd` do fornecedor
/// e `unit` é a unidade em que ele vende. O de-para com o SKU e a conversão de
/// unidade são da conferência de recebimento, não desta resposta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeItemDto {
    /// `CEST` (só em substituição tributária).
    pub cest: String,
    /// `CFOP` - natureza da operação do ponto de vista do fornecedor.
    pub cfop: String,
    /// `xProd` - descrição como o fornecedor a escreveu.
    pub description: String,
    /// `cEAN`. Vazio quando a nota traz `SEM GTIN` (o literal do leiaute **não**
    /// é devolvido como se fosse um código).
    pub gtin: String,
    /// Lotes (`<rastro>`) - vazio na maioria das notas, obrigatório em
    /// medicamento.
    pub lots: Vec<DfeItemLotDto>,
    /// `NCM`.
    pub ncm: String,
    /// `det/@nItem` - ordem do item no documento.
    pub number: i32,
    /// `qCom` - decimal como **string** (dinheiro e quantidade nunca viajam
    /// como número em JSON).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub quantity: Option<Decimal>,
    /// CBS, IBS e Imposto Seletivo declarados pelo fornecedor na linha. Ausente
    /// quando a nota não trouxe os grupos `<IBSCBS>` nem `<IS>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reform: Option<DfeItemReformDto>,
    /// `cProd` - código do produto no cadastro do fornecedor.
    pub supplier_code: String,
    /// `qTrib` - quantidade tributável, decimal como string.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub tax_quantity: Option<Decimal>,
    /// `uTrib` - unidade tributável.
    pub tax_unit: String,
    /// `vProd` - decimal como string.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub total_amount: Option<Decimal>,
    /// `uCom` - unidade comercial.
    pub unit: String,
    /// `vUnCom` - decimal como string (até 10 casas no leiaute).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub unit_price: Option<Decimal>,
}

/// Um lote (`<rastro>`) de um item recebido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeItemLotDto {
    /// `cAgreg`.
    pub aggregation_code: String,
    /// `dVal` (`AAAA-MM-DD`; `null` quando ausente).
    pub expires_on: Option<NaiveDate>,
    /// `nLote`.
    pub lot: String,
    /// `dFab` (`AAAA-MM-DD`; `null` quando ausente).
    pub manufactured_on: Option<NaiveDate>,
    /// `qLote` - decimal como string.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub quantity: Option<Decimal>,
}

/// Grupos da Reforma Tributária de um item recebido, como vieram no XML.
///
/// É o valor **declarado** pelo fornecedor, não crédito apropriável: se há
/// crédito depende do regime de quem recebe e do uso do bem. Todo campo é
/// string vazia quando a nota não o trouxe; decimais viajam como string.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeItemReformDto {
    /// `gIBSCBS/vBC`: base de cálculo de IBS e CBS.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub base_amount: Option<Decimal>,
    /// `vCBS`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub cbs_amount: Option<Decimal>,
    /// `pCBS`: alíquota da CBS, em percentual.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub cbs_rate: Option<Decimal>,
    /// `IBSCBS/cClassTrib`.
    pub cclasstrib: String,
    /// `IBSCBS/CST`.
    pub cst: String,
    /// `vIBS`: IBS total do item.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub ibs_amount: Option<Decimal>,
    /// `vIBSMun`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub ibs_mun_amount: Option<Decimal>,
    /// `pIBSMun`: alíquota municipal do IBS, em percentual.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub ibs_mun_rate: Option<Decimal>,
    /// `vIBSUF`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub ibs_uf_amount: Option<Decimal>,
    /// `pIBSUF`: alíquota estadual do IBS, em percentual.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub ibs_uf_rate: Option<Decimal>,
    /// `vIS`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub is_amount: Option<Decimal>,
    /// `vBCIS`.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub is_base_amount: Option<Decimal>,
    /// `IS/cClassTribIS`.
    pub is_cclasstrib: String,
    /// `IS/CSTIS`.
    pub is_cst: String,
    /// `pIS`: alíquota do Imposto Seletivo, em percentual.
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub is_rate: Option<Decimal>,
}

/// Itens de UM documento recebido.
///
/// **Sem envelope de paginação de propósito**: não é
/// coleção do tenant, é o conteúdo de um agregado, e o leiaute limita o
/// documento a 990 itens. `items` vazio é resposta legítima - o resumo
/// (`resNFe_v1.01`) que o Ambiente Nacional entrega na distribuição não carrega
/// `<det>` por layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeItemsDto {
    /// Itens na ordem do documento (`nItem`).
    pub items: Vec<DfeItemDto>,
}

/// Estado do cursor NSU do interessado (resposta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DfeSyncStateDto {
    /// CNPJ interessado.
    pub cnpj: String,
    /// Poll ativo.
    pub enabled: bool,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
    /// Último NSU consumido.
    #[serde(with = "crate::wire::exact")]
    pub last_nsu: i64,
    /// Última consulta (RFC3339; `null` = nunca consultado).
    pub last_polled_at: Option<DateTime<Utc>>,
    /// Maior NSU no AN (última resposta) - mede o atraso.
    #[serde(with = "crate::wire::exact")]
    pub max_nsu: i64,
}

/// Evento de um documento (cancelamento/CC-e).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DocumentEventDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Documento dono.
    pub document_id: String,
    /// Snowflake do evento.
    pub id: String,
    /// Sequência do evento por documento × tipo.
    pub nseq_evento: i32,
    /// Protocolo (`nProt`) do evento.
    pub protocol: String,
    /// `cStat` (135 = registrado e vinculado).
    pub status_code: i32,
    /// `xMotivo`.
    pub status_reason: String,
    /// Código do evento (`110111` cancelamento | `110110` CC-e).
    pub tp_evento: i32,
}

/// Lista de eventos de um documento (sem paginação - poucos por documento).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DocumentEventsListDto {
    /// Eventos do documento (mais antigo primeiro).
    pub items: Vec<DocumentEventDto>,
}

/// O pedido de emissão gravado (`GET /v1/fiscal/documents/{id}/payload`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DocumentPayloadDto {
    /// O payload como chegou na emissão, antes de os perfis virarem itens.
    pub payload: Map<String, Value>,
}

/// Snapshot de cálculo vinculado a um documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DocumentTaxSnapshotDto {
    /// Números, proveniência e selo. Ausente quando `found` é `false`.
    pub calculation: Option<TaxCalculationDto>,
    /// Mês da competência.
    pub competence_month: i32,
    /// Competência usada no cálculo.
    pub competence_year: i32,
    /// Quando o cálculo foi feito (RFC3339). `null` quando `found` é `false`.
    pub created_at: Option<DateTime<Utc>>,
    /// Divergências informado × calculado.
    pub divergences: Vec<TaxDivergenceDto>,
    /// Quantos itens tinham os **dois** lados e foram comparados. `0` com
    /// `divergences` vazio significa "nada a comparar", não "tudo bateu".
    pub dual_compared: i32,
    /// `false` = o documento foi emitido no modo **informado** (o normal). Não
    /// é erro, e a tela não deve tratá-lo como falha.
    pub found: bool,
}

/// Emitente fiscal (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmitterDto {
    /// CEP, 8 dígitos sem máscara (vazio = ausente).
    pub cep: String,
    /// CNPJ (apenas dígitos).
    pub cnpj: String,
    /// Complemento (vazio = ausente).
    pub complement: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// CRT (1=Simples, 2=Simples excesso, 3=Normal, 4=Simples/MEI).
    pub crt: i32,
    /// Bairro (vazio = ausente).
    pub district: String,
    /// Snowflake do emitente.
    pub id: String,
    /// Inscrição Estadual (vazio = ausente).
    pub ie: String,
    /// Razão social.
    pub legal_name: String,
    /// Código IBGE do município, 7 dígitos (vazio = ausente).
    pub municipality_code: String,
    /// Nome do município (vazio = ausente).
    pub municipality_name: String,
    /// Número (vazio = ausente).
    pub number: String,
    /// Organização dona do emitente (vazio = cadastro manual, sem vínculo).
    pub organization_id: String,
    /// Telefone (vazio = ausente).
    pub phone: String,
    /// Logradouro (vazio = ausente).
    pub street: String,
    /// Nome fantasia (vazio = ausente).
    pub trade_name: String,
    /// UF.
    pub uf: String,
}

/// Lista paginada de emitentes (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EmittersListDto {
    /// Emitentes da página.
    pub items: Vec<EmitterDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for EmittersListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for EmittersListDto {
    type Item = EmitterDto;
    fn into_items(self) -> Vec<EmitterDto> {
        self.items
    }
}

string_enum! {
    /// Saúde de um autorizador da SEFAZ no painel: só documenta os valores, o fio é texto.
    pub enum FiscalAuthorizerState {
        Operational = "operational",
        Impaired = "impaired",
        Unreachable = "unreachable",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Situação da ligação de emitente a certificado: só documenta os valores, o fio é texto.
    pub enum FiscalCertificateLinkStatus {
        Pending = "pending",
        Active = "active",
        Failed = "failed",
    }
}

string_enum! {
    /// Sentido da operação do documento fiscal (`tpNF`): só documenta os valores, o fio é texto.
    pub enum FiscalDocumentDirection {
        Outgoing = "outgoing",
        Incoming = "incoming",
    }
}

/// Documento fiscal (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalDocumentDto {
    /// Chave de acesso (44 dígitos; presente a partir de `generated`).
    pub access_key: String,
    /// Autorização (RFC3339; `null` enquanto não autorizado).
    pub authorized_at: Option<DateTime<Utc>>,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Link do DANFE em PDF (re-hospedado no `archive`; presente após autorização).
    pub danfe_url: String,
    /// Sentido (`tpNF`): `outgoing` (saída) | `incoming` (entrada).
    pub direction: FiscalDocumentDirection,
    /// CNPJ do emitente.
    pub emitter_cnpj: String,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
    /// Snowflake do documento.
    pub id: String,
    /// Modelo (`nfe` | `nfce`).
    pub model: String,
    /// Número (`nNF`).
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Protocolo (`nProt`; após autorização).
    pub protocol: String,
    /// Finalidade (`finNFe`): `normal` | `return` (devolução).
    pub purpose: String,
    /// Referência financeira externa (se informada na emissão).
    pub receivable_ref: String,
    /// Como emitir de novo: `same_number` | `new_number`; vazio quando não pode.
    pub reissue_mode: String,
    /// A nota rejeitada que esta substitui.
    pub reissue_of: String,
    /// Série.
    pub series: i32,
    /// Estado no ciclo de vida: `draft`, `generated`, `signed`, `validated`,
    /// `transmitting`, `authorized`, `rejected`, `denied`, `cancelled` ou
    /// `contingency`.
    pub status: FiscalDocumentStatus,
    /// O que fazer a seguir (vazio quando não há ação).
    pub status_action: String,
    /// `cStat` da SEFAZ.
    pub status_code: i32,
    /// Categoria do `cStat`: `success` | `fixable` | `registration` |
    /// `unavailable` | `denied` | `already_at_sefaz` | `unknown`.
    pub status_outcome: String,
    /// `xMotivo` da SEFAZ.
    pub status_reason: String,
    /// O `cStat` em palavras de quem opera (vazio sem `cStat`).
    pub status_title: String,
    /// A nota que substituiu esta.
    pub superseded_by: String,
}

string_enum! {
    /// Estado do documento fiscal no ciclo de vida: só documenta os valores, o fio é texto.
    pub enum FiscalDocumentStatus {
        Draft = "draft",
        Generated = "generated",
        Signed = "signed",
        Validated = "validated",
        Transmitting = "transmitting",
        Authorized = "authorized",
        Rejected = "rejected",
        Denied = "denied",
        Cancelled = "cancelled",
        Contingency = "contingency",
    }
}

/// Lista paginada de documentos (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FiscalDocumentsListDto {
    /// Documentos da página.
    pub items: Vec<FiscalDocumentDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for FiscalDocumentsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for FiscalDocumentsListDto {
    type Item = FiscalDocumentDto;
    fn into_items(self) -> Vec<FiscalDocumentDto> {
        self.items
    }
}

string_enum! {
    /// Motivo do cancelamento direto fechado: `deadline_expired` (passou o prazo
    /// do sistema, contado da emissão) ou `municipal_deadline_expired` (o Sefin
    /// recusou o último pedido com `E0822`, prazo do município).
    pub enum FiscalServiceInvoiceCancelBlock {
        DeadlineExpired = "deadline_expired",
        MunicipalDeadlineExpired = "municipal_deadline_expired",
    }
}

string_enum! {
    /// Estado da NFS-e: só documenta os valores, o fio é texto.
    pub enum FiscalServiceInvoiceStatus {
        Pending = "pending",
        Signed = "signed",
        Authorized = "authorized",
        Rejected = "rejected",
        Cancelled = "cancelled",
        Substituted = "substituted",
    }
}

string_enum! {
    /// Estado do pedido de pacote de XMLs: só documenta os valores, o fio é texto.
    pub enum FiscalXmlPackageStatus {
        Pending = "pending",
        Building = "building",
        Ready = "ready",
        Failed = "failed",
        Dead = "dead",
    }
}

/// Uma tabela importada (um arquivo de uma UF).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IbptTableDto {
    /// Snowflake da importação.
    pub id: String,
    /// Quando foi importada (RFC 3339).
    pub imported_at: DateTime<Utc>,
    /// Quem importou. Vazio em carga por script.
    pub imported_by: String,
    /// Quantas são NCM, as que a NF-e e a NFC-e usam.
    pub ncm_count: i32,
    /// Linhas do arquivo (NCM, NBS e LC 116).
    pub row_count: i32,
    /// SHA-256 do arquivo (hex minúsculo): o mesmo arquivo de novo não duplica.
    pub sha256: String,
    /// A fonte como o IBPT escreve (`IBPT/empresometro.com.br`).
    pub source: String,
    /// A chave que o cupom cita na fonte (`AA45DF`).
    pub source_key: String,
    /// `active` (a mais nova da UF) ou `superseded` (guardada para explicar
    /// as notas do período dela).
    pub status: IbptTableStatus,
    /// Sigla da UF.
    pub uf: String,
    /// Primeiro dia da vigência (`YYYY-MM-DD`).
    pub valid_from: String,
    /// Último dia da vigência, inclusive (`YYYY-MM-DD`).
    pub valid_to: String,
    /// Versão do IBPT (`26.2.C`).
    pub version: String,
}

/// Resposta da importação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IbptTableImportedDto {
    /// `false` = o mesmo arquivo já estava importado e nada mudou.
    pub created: bool,
    /// A tabela gravada, ou a que já existia com o mesmo arquivo.
    pub table: IbptTableDto,
}

string_enum! {
    /// Situação de uma tabela do IBPT importada: só documenta os valores, o fio
    /// é texto. `active` é a mais nova da UF; `superseded` fica guardada para
    /// explicar as notas do período dela.
    pub enum IbptTableStatus {
        Active = "active",
        Superseded = "superseded",
    }
}

/// Página das tabelas (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IbptTablesListDto {
    /// Tabelas da página, da importação mais nova para a mais antiga.
    pub items: Vec<IbptTableDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for IbptTablesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IbptTablesListDto {
    type Item = IbptTableDto;
    fn into_items(self) -> Vec<IbptTableDto> {
        self.items
    }
}

/// Uma linha da tabela por UF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IcmsUfRateDto {
    /// `single` | `double`.
    pub difal_base: String,
    /// FCP (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub fcp_rate: Decimal,
    /// Snowflake da linha (só cursor; a identidade é `uf` + `valid_from`).
    pub id: String,
    /// Alíquota interna sem FCP (decimal string).
    #[serde(with = "crate::wire::exact")]
    pub internal_rate: Decimal,
    /// Sigla da UF.
    pub uf: String,
    /// Última gravação (RFC 3339).
    pub updated_at: DateTime<Utc>,
    /// Primeiro dia em que vale (`YYYY-MM-DD`).
    pub valid_from: String,
}

/// Página da tabela (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IcmsUfRatesListDto {
    /// Linhas da página, todas as vigências.
    pub items: Vec<IcmsUfRateDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for IcmsUfRatesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for IcmsUfRatesListDto {
    type Item = IcmsUfRateDto;
    fn into_items(self) -> Vec<IcmsUfRateDto> {
        self.items
    }
}

/// Corpo de `POST /v1/fiscal/tax/ibpt/imports`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImportIbptTableBody {
    /// O CSV como o IBPT publica (`TabelaIBPTaxSP26.2.C.csv`), em base64
    /// padrão (RFC 4648, com padding). Até 5 MiB depois de decodificado.
    pub content_base64: String,
    /// Sigla da UF do arquivo (`SP`). Tem de bater com a UF que o arquivo diz.
    pub uf: String,
}

impl ImportIbptTableBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(content_base64: impl Into<String>, uf: impl Into<String>) -> Self {
        Self {
            content_base64: content_base64.into(),
            uf: uf.into(),
        }
    }
}

/// Faixa inutilizada (resposta).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InutilizationRangeDto {
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Código da UF (`cUF`).
    pub cuf: i32,
    /// CNPJ do emitente.
    pub emitter_cnpj: String,
    /// Snowflake do registro.
    pub id: String,
    /// Justificativa.
    pub justification: String,
    /// Modelo (`nfe` | `nfce`).
    pub model: String,
    /// Último número da faixa.
    #[serde(with = "crate::wire::exact")]
    pub number_end: i64,
    /// Primeiro número da faixa.
    #[serde(with = "crate::wire::exact")]
    pub number_start: i64,
    /// Protocolo (`nProt`) da inutilização.
    pub protocol: String,
    /// Série.
    pub series: i32,
    /// `cStat` (102 = homologada).
    pub status_code: i32,
    /// `xMotivo`.
    pub status_reason: String,
    /// Ano com 2 dígitos.
    pub year2: i32,
}

/// Lista paginada de inutilizações (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InutilizationsListDto {
    /// Faixas inutilizadas da página.
    pub items: Vec<InutilizationRangeDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for InutilizationsListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for InutilizationsListDto {
    type Item = InutilizationRangeDto;
    fn into_items(self) -> Vec<InutilizationRangeDto> {
        self.items
    }
}

/// Corpo de `POST /v1/fiscal/inutilizations` - inutiliza uma faixa de números.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct InutilizeRangeBody {
    /// CNPJ do emitente (apenas dígitos).
    pub emitter_cnpj: String,
    /// Ambiente: `production` | `homologation`.
    pub environment: String,
    /// Justificativa (15..=255 chars).
    pub justification: String,
    /// Modelo: `nfe` (55) | `nfce` (65).
    pub model: String,
    /// Último número da faixa (`nNFFin`).
    #[serde(with = "crate::wire::exact")]
    pub number_end: i64,
    /// Primeiro número da faixa (`nNFIni`).
    #[serde(with = "crate::wire::exact")]
    pub number_start: i64,
    /// Série.
    pub series: i32,
    /// Ano com 2 dígitos (`aa`).
    pub year2: i32,
}

impl InutilizeRangeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: InutilizeRangeBodyRequired) -> Self {
        Self {
            emitter_cnpj: required.emitter_cnpj,
            environment: required.environment,
            justification: required.justification,
            model: required.model,
            number_end: required.number_end,
            number_start: required.number_start,
            series: required.series,
            year2: required.year2,
        }
    }
}

/// Campos obrigatórios de [`InutilizeRangeBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct InutilizeRangeBodyRequired {
    /// CNPJ do emitente (apenas dígitos).
    pub emitter_cnpj: String,
    /// Ambiente: `production` | `homologation`.
    pub environment: String,
    /// Justificativa (15..=255 chars).
    pub justification: String,
    /// Modelo: `nfe` (55) | `nfce` (65).
    pub model: String,
    /// Último número da faixa (`nNFFin`).
    pub number_end: i64,
    /// Primeiro número da faixa (`nNFIni`).
    pub number_start: i64,
    /// Série.
    pub series: i32,
    /// Ano com 2 dígitos (`aa`).
    pub year2: i32,
}

/// Corpo de `POST /v1/fiscal/documents` - emite um DF-e (NF-e/NFC-e).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueDocumentBody {
    /// CNPJ do emitente (apenas dígitos; identidade vem do cadastro).
    ///
    /// Ausente = emitente da **organização ativa**, que é o caso comum
    /// desde que o cadastro passou a derivar da organização. Continua aceito
    /// para tenant com vários emitentes sem vínculo de org.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emitter_cnpj: Nullable<String>,
    /// Ambiente: `production` | `homologation`.
    pub environment: String,
    /// Chave de idempotência, obrigatória e única por tenant.
    /// Repetir devolve a nota já aceita, sem gastar outro número; sem ela,
    /// cada repetição emitia outra nota para a mesma venda. A tela gera uma
    /// por formulário.
    pub idempotency_key: String,
    /// Modelo: `nfe` (55) | `nfce` (65).
    pub model: String,
    /// Payload canônico do documento (objeto JSON do domínio: o motor o
    /// transforma no leiaute do Anexo I; aceita referência a perfil por item).
    /// Repassado como veio; quem o lê com rigor é o `fiscal`, e a forma
    /// publicada é a de `NfeIssuePayload`.
    pub payload: NfeIssuePayload,
    /// Referência financeira externa OPCIONAL (ex.: um contas-a-receber do
    /// Pay). Metadado da plataforma: nunca entra no XML.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub receivable_ref: Nullable<String>,
    /// Série da numeração.
    pub series: i32,
}

impl IssueDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        environment: impl Into<String>,
        idempotency_key: impl Into<String>,
        model: impl Into<String>,
        payload: NfeIssuePayload,
        series: i32,
    ) -> Self {
        Self {
            environment: environment.into(),
            idempotency_key: idempotency_key.into(),
            model: model.into(),
            payload,
            series,
            emitter_cnpj: Nullable::Absent,
            receivable_ref: Nullable::Absent,
        }
    }

    /// Preenche `emitter_cnpj`.
    #[must_use]
    #[inline]
    pub fn emitter_cnpj(mut self, emitter_cnpj: impl Into<Nullable<String>>) -> Self {
        self.emitter_cnpj = emitter_cnpj.into();
        self
    }

    /// Preenche `receivable_ref`.
    #[must_use]
    #[inline]
    pub fn receivable_ref(mut self, receivable_ref: impl Into<Nullable<String>>) -> Self {
        self.receivable_ref = receivable_ref.into();
        self
    }
}

/// Corpo de `POST /v1/fiscal/service-invoices`: emite uma NFS-e Nacional.
///
/// Emissão livre por API: valor, descrição e código do serviço vão no
/// pedido, sem catálogo. Use uma `idempotency_key` derivada do seu evento
/// (ex.: `mesa-98231`) para que um reenvio por falha de rede não emita duas
/// notas. Guia:.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IssueServiceInvoiceBody {
    /// Ambiente: `production` | `homologation` (produção restrita do Sefin).
    pub environment: String,
    /// Chave de idempotência, obrigatória e única por tenant.
    /// Repetir devolve a nota já aceita, sem gastar outro número.
    pub idempotency_key: String,
    /// O pedido: tomador, serviço, valor, tributação do ISSQN, retenções e
    /// total aproximado. Valores em dinheiro como texto decimal. Série e
    /// número não entram aqui. Repassado como veio; a forma publicada é a de
    /// `NfseIssuePayload`.
    pub payload: NfseIssuePayload,
    /// CNPJ do prestador (apenas dígitos). Ausente = o emitente da
    /// organização ativa.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub provider_cnpj: Nullable<String>,
    /// Série da DPS (1-49999).
    pub series: i32,
}

impl IssueServiceInvoiceBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        environment: impl Into<String>,
        idempotency_key: impl Into<String>,
        payload: NfseIssuePayload,
        series: i32,
    ) -> Self {
        Self {
            environment: environment.into(),
            idempotency_key: idempotency_key.into(),
            payload,
            series,
            provider_cnpj: Nullable::Absent,
        }
    }

    /// Preenche `provider_cnpj`.
    #[must_use]
    #[inline]
    pub fn provider_cnpj(mut self, provider_cnpj: impl Into<Nullable<String>>) -> Self {
        self.provider_cnpj = provider_cnpj.into();
        self
    }
}

/// Resultado de um item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ItemTaxResultDto {
    /// Linha do item.
    pub line: i32,
    /// Tributos calculados, na ordem da cascata (IS antes de IBS/CBS).
    pub tributes: Vec<TributeOutcomeDto>,
}

/// Corpo de `POST /v1/fiscal/certificate-links`: liga o emitente a um
/// certificado A1 que mora num cofre de arquivos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkCertificateBody {
    /// CNPJ do emitente (apenas dígitos).
    pub emitter_cnpj: String,
    /// Apelido do arquivo no cofre: `certificado_a1`, `files.certificado_a1`
    /// ou a referência inteira `{{ files.certificado_a1 }}`.
    pub file_name: String,
    /// Snowflake do cofre de arquivos.
    pub vault_id: String,
}

impl LinkCertificateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        emitter_cnpj: impl Into<String>,
        file_name: impl Into<String>,
        vault_id: impl Into<String>,
    ) -> Self {
        Self {
            emitter_cnpj: emitter_cnpj.into(),
            file_name: file_name.into(),
            vault_id: vault_id.into(),
        }
    }
}

/// Corpo de `POST /v1/fiscal/dfe/documents/{id}/manifest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ManifestDfeBody {
    /// Justificativa (15..=255 chars) - obrigatória APENAS para `not_performed`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub justification: Nullable<String>,
    /// Manifestação: `confirmation` | `awareness` | `unawareness` | `not_performed`.
    pub manifestation: String,
}

impl ManifestDfeBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(manifestation: impl Into<String>) -> Self {
        Self {
            manifestation: manifestation.into(),
            justification: Nullable::Absent,
        }
    }

    /// Preenche `justification`.
    #[must_use]
    #[inline]
    pub fn justification(mut self, justification: impl Into<Nullable<String>>) -> Self {
        self.justification = justification.into();
        self
    }
}

/// Convênio do município com a NFS-e Nacional, como o ADN informa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MunicipalAgreementDto {
    /// Permite aproveitamento de créditos: `yes` | `no` | `undefined`.
    pub credit_use: String,
    /// Tipo do convênio: `full` | `simplified` | `unknown` (código fora do contrato).
    pub kind: MunicipalAgreementKind,
    /// Usa a apuração nacional: `yes` | `no` | `undefined`.
    pub national_assessment: String,
    /// Usa o ambiente de dados nacional: `yes` | `no` | `undefined`.
    pub national_environment: String,
    /// Usa o emissor público nacional: `yes` | `no` | `undefined`.
    pub national_issuer: String,
    /// Emissão padrão da RFB: `yes` | `no` | `undefined`.
    pub rfb_default_issuance: String,
}

string_enum! {
    /// Tipo do convênio do município: só documenta os valores, o fio é texto.
    pub enum MunicipalAgreementKind {
        Full = "full",
        Simplified = "simplified",
        Unknown = "unknown",
    }
}

string_enum! {
    /// Se o ADN publica o convênio: só documenta os valores, o fio é texto.
    pub enum MunicipalAgreementStatus {
        Found = "found",
        Missing = "missing",
    }
}

/// Parâmetros municipais da NFS-e Nacional (consulta informativa ao ADN).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MunicipalParametersDto {
    /// O convênio, quando `agreement_status` = `found`.
    pub agreement: Option<MunicipalAgreementDto>,
    /// Mensagem do ADN quando `missing` (vazio nos demais casos).
    pub agreement_message: String,
    /// `found` | `missing` (município sem convênio publicado no ADN).
    pub agreement_status: MunicipalAgreementStatus,
    /// Competência consultada `AAAA-MM-DD`.
    pub competence: String,
    /// Código IBGE consultado.
    pub municipality: String,
    /// Alíquotas vigentes, quando `rates_status` = `found`.
    pub rates: Vec<MunicipalServiceRateDto>,
    /// Mensagem do ADN quando `missing` (vazio nos demais casos).
    pub rates_message: String,
    /// `not_requested` (sem NBS) | `found` | `missing`.
    pub rates_status: MunicipalRatesStatus,
}

string_enum! {
    /// Se o ADN publica a alíquota do serviço: só documenta os valores, o fio é texto.
    pub enum MunicipalRatesStatus {
        NotRequested = "not_requested",
        Found = "found",
        Missing = "missing",
    }
}

/// Alíquota do serviço no município, como o ADN informa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MunicipalServiceRateDto {
    /// Incidência informada pelo município (vazio = não informada).
    pub incidence: String,
    /// Alíquota em percentual, decimal em texto (vazio = não informada).
    pub rate_percent: String,
    /// Início da vigência `AAAA-MM-DD` (vazio = não informado).
    pub valid_from: String,
    /// Fim da vigência `AAAA-MM-DD` (vazio = sem fim).
    pub valid_to: String,
}

/// Endereço (`enderEmit`/`enderDest`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeAddress {
    /// CEP, 8 dígitos sem máscara.
    pub cep: String,
    /// Complemento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// Bairro.
    pub district: String,
    /// Código IBGE do município (7 dígitos).
    pub municipality_code: String,
    /// Nome do município.
    pub municipality_name: String,
    /// Número.
    pub number: String,
    /// Telefone.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub phone: Nullable<String>,
    /// Logradouro.
    pub street: String,
    /// UF (2 letras).
    pub uf: String,
}

impl NfeAddress {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: NfeAddressRequired) -> Self {
        Self {
            cep: required.cep,
            district: required.district,
            municipality_code: required.municipality_code,
            municipality_name: required.municipality_name,
            number: required.number,
            street: required.street,
            uf: required.uf,
            complement: Nullable::Absent,
            phone: Nullable::Absent,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<Nullable<String>>) -> Self {
        self.phone = phone.into();
        self
    }
}

/// Campos obrigatórios de [`NfeAddress`].
#[derive(Debug, Clone, PartialEq)]
pub struct NfeAddressRequired {
    /// CEP, 8 dígitos sem máscara.
    pub cep: String,
    /// Bairro.
    pub district: String,
    /// Código IBGE do município (7 dígitos).
    pub municipality_code: String,
    /// Nome do município.
    pub municipality_name: String,
    /// Número.
    pub number: String,
    /// Logradouro.
    pub street: String,
    /// UF (2 letras).
    pub uf: String,
}

/// Dados da transação do cartão ou do PIX (`card`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct NfeCard {
    /// CNPJ de quem processou, com ou sem máscara.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub acquirer_cnpj: Nullable<String>,
    /// Código de autorização (`cAut`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub authorization: Nullable<String>,
    /// Bandeira.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub brand: Nullable<NfeCardBrand>,
}

impl NfeCard {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            acquirer_cnpj: Nullable::Absent,
            authorization: Nullable::Absent,
            brand: Nullable::Absent,
        }
    }

    /// Preenche `acquirer_cnpj`.
    #[must_use]
    #[inline]
    pub fn acquirer_cnpj(mut self, acquirer_cnpj: impl Into<Nullable<String>>) -> Self {
        self.acquirer_cnpj = acquirer_cnpj.into();
        self
    }

    /// Preenche `authorization`.
    #[must_use]
    #[inline]
    pub fn authorization(mut self, authorization: impl Into<Nullable<String>>) -> Self {
        self.authorization = authorization.into();
        self
    }

    /// Preenche `brand`.
    #[must_use]
    #[inline]
    pub fn brand(mut self, brand: impl Into<Nullable<NfeCardBrand>>) -> Self {
        self.brand = brand.into();
        self
    }
}

string_enum! {
    /// Bandeira do cartão (`tBand`).
    pub enum NfeCardBrand {
        Visa = "visa",
        Mastercard = "mastercard",
        Amex = "amex",
        Sorocred = "sorocred",
        Diners = "diners",
        Elo = "elo",
        Hipercard = "hipercard",
        Aura = "aura",
        Cabal = "cabal",
        Other = "other",
    }
}

/// Transportador (`transporta`): CNPJ ou CPF, nunca os dois.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeCarrier {
    /// CNPJ.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cnpj: Nullable<String>,
    /// CPF.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cpf: Nullable<String>,
    /// Razão social ou nome.
    pub name: String,
}

impl NfeCarrier {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            cnpj: Nullable::Absent,
            cpf: Nullable::Absent,
        }
    }

    /// Preenche `cnpj`.
    #[must_use]
    #[inline]
    pub fn cnpj(mut self, cnpj: impl Into<Nullable<String>>) -> Self {
        self.cnpj = cnpj.into();
        self
    }

    /// Preenche `cpf`.
    #[must_use]
    #[inline]
    pub fn cpf(mut self, cpf: impl Into<Nullable<String>>) -> Self {
        self.cpf = cpf.into();
        self
    }
}

string_enum! {
    /// Destino da operação.
    pub enum NfeDestination {
        Internal = "internal",
        Interstate = "interstate",
        Abroad = "abroad",
    }
}

string_enum! {
    /// Sentido da operação.
    pub enum NfeDirection {
        Outgoing = "outgoing",
        Incoming = "incoming",
    }
}

/// FCP de um grupo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeFcp {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl NfeFcp {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, rate: Decimal) -> Self {
        Self { amount, rate }
    }
}

string_enum! {
    /// Modalidade do frete.
    pub enum NfeFreight {
        None = "none",
        Sender = "sender",
        Recipient = "recipient",
    }
}

/// `ICMSSN102`: Simples Nacional, CSOSN sem valor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsSimplesNacional {
    /// CSOSN.
    pub csosn: i32,
    /// Origem da mercadoria (0 a 8).
    pub origin: i32,
}

impl NfeIcmsSimplesNacional {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(csosn: i32, origin: i32) -> Self {
        Self { csosn, origin }
    }
}

/// `ICMS00`: tributação integral.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsFullyTaxed {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// FCP.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fcp: Nullable<NfeFcp>,
    /// Origem da mercadoria.
    pub origin: i32,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl NfeIcmsFullyTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, base: Decimal, origin: i32, rate: Decimal) -> Self {
        Self {
            amount,
            base,
            origin,
            rate,
            fcp: Nullable::Absent,
        }
    }

    /// Preenche `fcp`.
    #[must_use]
    #[inline]
    pub fn fcp(mut self, fcp: impl Into<Nullable<NfeFcp>>) -> Self {
        self.fcp = fcp.into();
        self
    }
}

/// `ICMS40`: CST 40, 41 ou 50, sem valor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsNotTaxed {
    /// CST.
    pub cst: i32,
    /// Origem da mercadoria.
    pub origin: i32,
}

impl NfeIcmsNotTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: i32, origin: i32) -> Self {
        Self { cst, origin }
    }
}

/// `ICMS10`: ICMS próprio e ST por MVA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsSubstitution {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// FCP.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fcp: Nullable<NfeFcp>,
    /// Origem da mercadoria.
    pub origin: i32,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
    /// Valores da ST.
    pub st: NfeSt,
}

impl NfeIcmsSubstitution {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, base: Decimal, origin: i32, rate: Decimal, st: NfeSt) -> Self {
        Self {
            amount,
            base,
            origin,
            rate,
            st,
            fcp: Nullable::Absent,
        }
    }

    /// Preenche `fcp`.
    #[must_use]
    #[inline]
    pub fn fcp(mut self, fcp: impl Into<Nullable<NfeFcp>>) -> Self {
        self.fcp = fcp.into();
        self
    }
}

/// `ICMS60`: ST recolhida antes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsSubstitutionCharged {
    /// Origem da mercadoria.
    pub origin: i32,
}

impl NfeIcmsSubstitutionCharged {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: i32) -> Self {
        Self { origin }
    }
}

/// `ICMSSN202`: Simples com ST.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsSimplesSubstitution {
    /// CSOSN (202 ou 203).
    pub csosn: i32,
    /// Origem da mercadoria.
    pub origin: i32,
    /// Valores da ST.
    pub st: NfeSt,
}

impl NfeIcmsSimplesSubstitution {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(csosn: i32, origin: i32, st: NfeSt) -> Self {
        Self { csosn, origin, st }
    }
}

/// `ICMSSN500`: Simples, ST recolhida antes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsSimplesSubstitutionCharged {
    /// Origem da mercadoria.
    pub origin: i32,
}

impl NfeIcmsSimplesSubstitutionCharged {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: i32) -> Self {
        Self { origin }
    }
}

/// `ICMS90`, só na devolução: `base`, `rate` e `amount` vêm os três ou
/// nenhum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsOther {
    /// Valor.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Base de cálculo.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub base: Nullable<Decimal>,
    /// FCP.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fcp: Nullable<NfeFcp>,
    /// Origem da mercadoria.
    pub origin: i32,
    /// Alíquota, em percentual.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub rate: Nullable<Decimal>,
    /// Valores da ST.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub st: Nullable<NfeSt>,
}

impl NfeIcmsOther {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: i32) -> Self {
        Self {
            origin,
            amount: Nullable::Absent,
            base: Nullable::Absent,
            fcp: Nullable::Absent,
            rate: Nullable::Absent,
            st: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `base`.
    #[must_use]
    #[inline]
    pub fn base(mut self, base: impl Into<Nullable<Decimal>>) -> Self {
        self.base = base.into();
        self
    }

    /// Preenche `fcp`.
    #[must_use]
    #[inline]
    pub fn fcp(mut self, fcp: impl Into<Nullable<NfeFcp>>) -> Self {
        self.fcp = fcp.into();
        self
    }

    /// Preenche `rate`.
    #[must_use]
    #[inline]
    pub fn rate(mut self, rate: impl Into<Nullable<Decimal>>) -> Self {
        self.rate = rate.into();
        self
    }

    /// Preenche `st`.
    #[must_use]
    #[inline]
    pub fn st(mut self, st: impl Into<Nullable<NfeSt>>) -> Self {
        self.st = st.into();
        self
    }
}

/// `ICMSSN900`, só na devolução, sem FCP próprio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsSimplesOther {
    /// Valor.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub amount: Nullable<Decimal>,
    /// Base de cálculo.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub base: Nullable<Decimal>,
    /// Origem da mercadoria.
    pub origin: i32,
    /// Alíquota, em percentual.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub rate: Nullable<Decimal>,
    /// Valores da ST.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub st: Nullable<NfeSt>,
}

impl NfeIcmsSimplesOther {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: i32) -> Self {
        Self {
            origin,
            amount: Nullable::Absent,
            base: Nullable::Absent,
            rate: Nullable::Absent,
            st: Nullable::Absent,
        }
    }

    /// Preenche `amount`.
    #[must_use]
    #[inline]
    pub fn amount(mut self, amount: impl Into<Nullable<Decimal>>) -> Self {
        self.amount = amount.into();
        self
    }

    /// Preenche `base`.
    #[must_use]
    #[inline]
    pub fn base(mut self, base: impl Into<Nullable<Decimal>>) -> Self {
        self.base = base.into();
        self
    }

    /// Preenche `rate`.
    #[must_use]
    #[inline]
    pub fn rate(mut self, rate: impl Into<Nullable<Decimal>>) -> Self {
        self.rate = rate.into();
        self
    }

    /// Preenche `st`.
    #[must_use]
    #[inline]
    pub fn st(mut self, st: impl Into<Nullable<NfeSt>>) -> Self {
        self.st = st.into();
        self
    }
}

tagged_union! {
    /// Grupo ICMS do item; `type` escolhe a variante.
    pub enum NfeIcms by "type" {
        SimplesNacional(NfeIcmsSimplesNacional) = "simples_nacional",
        FullyTaxed(NfeIcmsFullyTaxed) = "fully_taxed",
        NotTaxed(NfeIcmsNotTaxed) = "not_taxed",
        Substitution(NfeIcmsSubstitution) = "substitution",
        SubstitutionCharged(NfeIcmsSubstitutionCharged) = "substitution_charged",
        SimplesSubstitution(NfeIcmsSimplesSubstitution) = "simples_substitution",
        SimplesSubstitutionCharged(NfeIcmsSimplesSubstitutionCharged) = "simples_substitution_charged",
        Other(NfeIcmsOther) = "other",
        SimplesOther(NfeIcmsSimplesOther) = "simples_other",
    }
}

/// DIFAL (`ICMSUFDest`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIcmsUfDest {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo na UF de destino.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// Alíquota interna da UF de destino.
    #[serde(with = "crate::wire::exact")]
    pub dest_rate: Decimal,
    /// FCP da UF de destino.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fcp: Nullable<NfeFcp>,
    /// Alíquota interestadual: `4.00`, `7.00` ou `12.00`.
    #[serde(with = "crate::wire::exact")]
    pub inter_rate: Decimal,
}

impl NfeIcmsUfDest {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, base: Decimal, dest_rate: Decimal, inter_rate: Decimal) -> Self {
        Self {
            amount,
            base,
            dest_rate,
            inter_rate,
            fcp: Nullable::Absent,
        }
    }

    /// Preenche `fcp`.
    #[must_use]
    #[inline]
    pub fn fcp(mut self, fcp: impl Into<Nullable<NfeFcp>>) -> Self {
        self.fcp = fcp.into();
        self
    }
}

string_enum! {
    /// Indicador da IE do destinatário.
    pub enum NfeIeIndicator {
        Taxpayer = "taxpayer",
        Exempt = "exempt",
        NonTaxpayer = "non_taxpayer",
    }
}

/// Plataforma intermediadora (`infIntermed`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIntermediary {
    /// CNPJ da plataforma, com ou sem máscara.
    pub cnpj: String,
    /// Identificação do vendedor na plataforma (`idCadIntTran`).
    pub seller_id: String,
}

impl NfeIntermediary {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cnpj: impl Into<String>, seller_id: impl Into<String>) -> Self {
        Self {
            cnpj: cnpj.into(),
            seller_id: seller_id.into(),
        }
    }
}

/// `IPITrib` (CST 00, 49, 50, 99).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIpiTaxed {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// CST.
    pub cst: String,
    /// Enquadramento (`cEnq`, 3 dígitos).
    pub enq: String,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl NfeIpiTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        base: Decimal,
        cst: impl Into<String>,
        enq: impl Into<String>,
        rate: Decimal,
    ) -> Self {
        Self {
            amount,
            base,
            cst: cst.into(),
            enq: enq.into(),
            rate,
        }
    }
}

/// `IPINT` (CST 01 a 05, 51 a 55).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIpiNotTaxed {
    /// CST.
    pub cst: String,
    /// Enquadramento (`cEnq`, 3 dígitos).
    pub enq: String,
}

impl NfeIpiNotTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: impl Into<String>, enq: impl Into<String>) -> Self {
        Self {
            cst: cst.into(),
            enq: enq.into(),
        }
    }
}

tagged_union! {
    /// Grupo IPI do item; `type` escolhe a variante.
    pub enum NfeIpi by "type" {
        Taxed(NfeIpiTaxed) = "taxed",
        NotTaxed(NfeIpiNotTaxed) = "not_taxed",
    }
}

/// IPI devolvido (`impostoDevol`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIpiReturn {
    /// `vIPIDevol`: valor do IPI devolvido.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// `pDevol`: percentual da mercadoria devolvida.
    #[serde(with = "crate::wire::exact")]
    pub percent: Decimal,
}

impl NfeIpiReturn {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, percent: Decimal) -> Self {
        Self { amount, percent }
    }
}

/// Pedido da NF-e/NFC-e (`payload` de `POST /v1/fiscal/documents`). Presentes, valem
/// como vieram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeIssuePayload {
    /// Informações complementares (`infCpl`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub additional_info: Nullable<String>,
    /// Transportador (`transporta`); obrigatório na NFC-e de entrega a
    /// domicílio.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub carrier: Nullable<NfeCarrier>,
    /// Destino da operação (`idDest`). Ausente: deduzido das UFs.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub destination: Nullable<NfeDestination>,
    /// Sentido da operação (`tpNF`).
    pub direction: NfeDirection,
    /// Endereço do emitente (`enderEmit`). Ausente: o do cadastro.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub emitter_address: Nullable<NfeAddress>,
    /// Operação com consumidor final (`indFinal`).
    pub final_consumer: bool,
    /// Modalidade do frete (`modFrete`).
    pub freight: NfeFreight,
    /// Plataforma onde a venda remota foi fechada (`infIntermed`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub intermediary: Nullable<NfeIntermediary>,
    /// `dhEmi`, RFC 3339 com offset (`2026-07-17T10:30:00-03:00`). Ausente:
    /// agora.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub issued_at: Nullable<String>,
    /// Itens (`det`): completos ou por referência a perfil de produto.
    pub items: Vec<NfeItemEntry>,
    /// Município do fato gerador (`cMunFG`, IBGE 7 dígitos). Ausente: o do
    /// emitente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipality_code: Nullable<String>,
    /// Natureza da operação (`natOp`).
    pub nature: String,
    /// Pagamentos (`pag`).
    pub payments: Vec<NfePayment>,
    /// Indicador de presença (`indPres`).
    pub presence: NfePresence,
    /// Finalidade (`finNFe`). Ausente: `normal`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub purpose: Nullable<NfePurpose>,
    /// Destinatário (`dest`). Ausente na NFC-e de balcão.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recipient: Nullable<NfeRecipient>,
    /// Chaves de acesso (44 dígitos) citadas em `NFref`; na devolução, a da
    /// nota de origem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<String>>,
    /// Como o IBS, a CBS e o Seletivo entram na nota. Ausente: `informed`.
    /// Instrução de processamento: não vai para o documento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub tax_mode: Nullable<NfeTaxMode>,
}

impl NfeIssuePayload {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: NfeIssuePayloadRequired) -> Self {
        Self {
            direction: required.direction,
            final_consumer: required.final_consumer,
            freight: required.freight,
            items: required.items,
            nature: required.nature,
            payments: required.payments,
            presence: required.presence,
            additional_info: Nullable::Absent,
            carrier: Nullable::Absent,
            destination: Nullable::Absent,
            emitter_address: Nullable::Absent,
            intermediary: Nullable::Absent,
            issued_at: Nullable::Absent,
            municipality_code: Nullable::Absent,
            purpose: Nullable::Absent,
            recipient: Nullable::Absent,
            references: None,
            tax_mode: Nullable::Absent,
        }
    }

    /// Preenche `additional_info`.
    #[must_use]
    #[inline]
    pub fn additional_info(mut self, additional_info: impl Into<Nullable<String>>) -> Self {
        self.additional_info = additional_info.into();
        self
    }

    /// Preenche `carrier`.
    #[must_use]
    #[inline]
    pub fn carrier(mut self, carrier: impl Into<Nullable<NfeCarrier>>) -> Self {
        self.carrier = carrier.into();
        self
    }

    /// Preenche `destination`.
    #[must_use]
    #[inline]
    pub fn destination(mut self, destination: impl Into<Nullable<NfeDestination>>) -> Self {
        self.destination = destination.into();
        self
    }

    /// Preenche `emitter_address`.
    #[must_use]
    #[inline]
    pub fn emitter_address(mut self, emitter_address: impl Into<Nullable<NfeAddress>>) -> Self {
        self.emitter_address = emitter_address.into();
        self
    }

    /// Preenche `intermediary`.
    #[must_use]
    #[inline]
    pub fn intermediary(mut self, intermediary: impl Into<Nullable<NfeIntermediary>>) -> Self {
        self.intermediary = intermediary.into();
        self
    }

    /// Preenche `issued_at`.
    #[must_use]
    #[inline]
    pub fn issued_at(mut self, issued_at: impl Into<Nullable<String>>) -> Self {
        self.issued_at = issued_at.into();
        self
    }

    /// Preenche `municipality_code`.
    #[must_use]
    #[inline]
    pub fn municipality_code(mut self, municipality_code: impl Into<Nullable<String>>) -> Self {
        self.municipality_code = municipality_code.into();
        self
    }

    /// Preenche `purpose`.
    #[must_use]
    #[inline]
    pub fn purpose(mut self, purpose: impl Into<Nullable<NfePurpose>>) -> Self {
        self.purpose = purpose.into();
        self
    }

    /// Preenche `recipient`.
    #[must_use]
    #[inline]
    pub fn recipient(mut self, recipient: impl Into<Nullable<NfeRecipient>>) -> Self {
        self.recipient = recipient.into();
        self
    }

    /// Preenche `references`.
    #[must_use]
    #[inline]
    pub fn references(mut self, references: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.references = Some(references.into_iter().map(Into::into).collect());
        self
    }

    /// Preenche `tax_mode`.
    #[must_use]
    #[inline]
    pub fn tax_mode(mut self, tax_mode: impl Into<Nullable<NfeTaxMode>>) -> Self {
        self.tax_mode = tax_mode.into();
        self
    }
}

/// Campos obrigatórios de [`NfeIssuePayload`].
#[derive(Debug, Clone, PartialEq)]
pub struct NfeIssuePayloadRequired {
    /// Sentido da operação (`tpNF`).
    pub direction: NfeDirection,
    /// Operação com consumidor final (`indFinal`).
    pub final_consumer: bool,
    /// Modalidade do frete (`modFrete`).
    pub freight: NfeFreight,
    /// Itens (`det`): completos ou por referência a perfil de produto.
    pub items: Vec<NfeItemEntry>,
    /// Natureza da operação (`natOp`).
    pub nature: String,
    /// Pagamentos (`pag`).
    pub payments: Vec<NfePayment>,
    /// Indicador de presença (`indPres`).
    pub presence: NfePresence,
}

/// Item completo (`det`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeItem {
    /// `cBenef`: 8 ou 10 caracteres, ou `SEM CBENEF`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub benefit_code: Nullable<String>,
    /// `cClassTrib` do item (6 dígitos), usado por `tax_mode: calculated`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cclasstrib: Nullable<String>,
    /// `cClassTribIS` do item (6 dígitos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cclasstrib_is: Nullable<String>,
    /// CEST (7 dígitos), obrigatório com ST.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cest: Nullable<String>,
    /// CFOP (4 dígitos).
    pub cfop: String,
    /// Código interno (`cProd`).
    pub code: String,
    /// Grupo COFINS.
    pub cofins: NfeTax,
    /// Descrição (`xProd`).
    pub description: String,
    /// `EXTIPI` (2 ou 3 dígitos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub extipi: Nullable<String>,
    /// GTIN (`cEAN`). Ausente: SEM GTIN.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Grupo ICMS.
    pub icms: NfeIcms,
    /// DIFAL (`ICMSUFDest`). Ausente: sem DIFAL.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub icms_uf_dest: Nullable<NfeIcmsUfDest>,
    /// Grupo IPI. Ausente: sem IPI.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ipi: Nullable<NfeIpi>,
    /// IPI devolvido (`impostoDevol`), só na devolução.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ipi_return: Nullable<NfeIpiReturn>,
    /// CNPJ do fabricante (`CNPJFab`), obrigatório com `scale: not_relevant`
    /// e proibido fora dele.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub manufacturer_cnpj: Nullable<String>,
    /// NCM (8 dígitos).
    pub ncm: String,
    /// Item da nota de origem que esta linha devolve.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin: Nullable<NfeItemOrigin>,
    /// Grupo PIS.
    pub pis: NfeTax,
    /// Quantidade (`qCom`), decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// IBS, CBS e Seletivo informados (`IBSCBS`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub reforma: Nullable<NfeReforma>,
    /// Escala de produção (`indEscala`), só com `cest`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scale: Nullable<NfeScale>,
    /// Unidade tributável diferente da comercial.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub taxable_unit: Nullable<NfeTaxableUnit>,
    /// Valor total da linha (`vProd`), decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub total: Decimal,
    /// Unidade comercial (`uCom`).
    pub unit: String,
    /// Valor unitário (`vUnCom`), decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
    /// Veículo novo (`veicProd`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub vehicle: Nullable<NfeVehicle>,
}

impl NfeItem {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: NfeItemRequired) -> Self {
        Self {
            cfop: required.cfop,
            code: required.code,
            cofins: required.cofins,
            description: required.description,
            icms: required.icms,
            ncm: required.ncm,
            pis: required.pis,
            quantity: required.quantity,
            total: required.total,
            unit: required.unit,
            unit_price: required.unit_price,
            benefit_code: Nullable::Absent,
            cclasstrib: Nullable::Absent,
            cclasstrib_is: Nullable::Absent,
            cest: Nullable::Absent,
            extipi: Nullable::Absent,
            gtin: Nullable::Absent,
            icms_uf_dest: Nullable::Absent,
            ipi: Nullable::Absent,
            ipi_return: Nullable::Absent,
            manufacturer_cnpj: Nullable::Absent,
            origin: Nullable::Absent,
            reforma: Nullable::Absent,
            scale: Nullable::Absent,
            taxable_unit: Nullable::Absent,
            vehicle: Nullable::Absent,
        }
    }

    /// Preenche `benefit_code`.
    #[must_use]
    #[inline]
    pub fn benefit_code(mut self, benefit_code: impl Into<Nullable<String>>) -> Self {
        self.benefit_code = benefit_code.into();
        self
    }

    /// Preenche `cclasstrib`.
    #[must_use]
    #[inline]
    pub fn cclasstrib(mut self, cclasstrib: impl Into<Nullable<String>>) -> Self {
        self.cclasstrib = cclasstrib.into();
        self
    }

    /// Preenche `cclasstrib_is`.
    #[must_use]
    #[inline]
    pub fn cclasstrib_is(mut self, cclasstrib_is: impl Into<Nullable<String>>) -> Self {
        self.cclasstrib_is = cclasstrib_is.into();
        self
    }

    /// Preenche `cest`.
    #[must_use]
    #[inline]
    pub fn cest(mut self, cest: impl Into<Nullable<String>>) -> Self {
        self.cest = cest.into();
        self
    }

    /// Preenche `extipi`.
    #[must_use]
    #[inline]
    pub fn extipi(mut self, extipi: impl Into<Nullable<String>>) -> Self {
        self.extipi = extipi.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `icms_uf_dest`.
    #[must_use]
    #[inline]
    pub fn icms_uf_dest(mut self, icms_uf_dest: impl Into<Nullable<NfeIcmsUfDest>>) -> Self {
        self.icms_uf_dest = icms_uf_dest.into();
        self
    }

    /// Preenche `ipi`.
    #[must_use]
    #[inline]
    pub fn ipi(mut self, ipi: impl Into<Nullable<NfeIpi>>) -> Self {
        self.ipi = ipi.into();
        self
    }

    /// Preenche `ipi_return`.
    #[must_use]
    #[inline]
    pub fn ipi_return(mut self, ipi_return: impl Into<Nullable<NfeIpiReturn>>) -> Self {
        self.ipi_return = ipi_return.into();
        self
    }

    /// Preenche `manufacturer_cnpj`.
    #[must_use]
    #[inline]
    pub fn manufacturer_cnpj(mut self, manufacturer_cnpj: impl Into<Nullable<String>>) -> Self {
        self.manufacturer_cnpj = manufacturer_cnpj.into();
        self
    }

    /// Preenche `origin`.
    #[must_use]
    #[inline]
    pub fn origin(mut self, origin: impl Into<Nullable<NfeItemOrigin>>) -> Self {
        self.origin = origin.into();
        self
    }

    /// Preenche `reforma`.
    #[must_use]
    #[inline]
    pub fn reforma(mut self, reforma: impl Into<Nullable<NfeReforma>>) -> Self {
        self.reforma = reforma.into();
        self
    }

    /// Preenche `scale`.
    #[must_use]
    #[inline]
    pub fn scale(mut self, scale: impl Into<Nullable<NfeScale>>) -> Self {
        self.scale = scale.into();
        self
    }

    /// Preenche `taxable_unit`.
    #[must_use]
    #[inline]
    pub fn taxable_unit(mut self, taxable_unit: impl Into<Nullable<NfeTaxableUnit>>) -> Self {
        self.taxable_unit = taxable_unit.into();
        self
    }

    /// Preenche `vehicle`.
    #[must_use]
    #[inline]
    pub fn vehicle(mut self, vehicle: impl Into<Nullable<NfeVehicle>>) -> Self {
        self.vehicle = vehicle.into();
        self
    }
}

/// Campos obrigatórios de [`NfeItem`].
#[derive(Debug, Clone, PartialEq)]
pub struct NfeItemRequired {
    /// CFOP (4 dígitos).
    pub cfop: String,
    /// Código interno (`cProd`).
    pub code: String,
    /// Grupo COFINS.
    pub cofins: NfeTax,
    /// Descrição (`xProd`).
    pub description: String,
    /// Grupo ICMS.
    pub icms: NfeIcms,
    /// NCM (8 dígitos).
    pub ncm: String,
    /// Grupo PIS.
    pub pis: NfeTax,
    /// Quantidade (`qCom`), decimal em texto.
    pub quantity: Decimal,
    /// Valor total da linha (`vProd`), decimal em texto.
    pub total: Decimal,
    /// Unidade comercial (`uCom`).
    pub unit: String,
    /// Valor unitário (`vUnCom`), decimal em texto.
    pub unit_price: Decimal,
}

/// Uma linha de `items`: o item completo ou a referência a um perfil de
/// produto (o serviço troca a referência pelo item completo, com os tributos
/// calculados a partir do perfil).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(untagged)]
pub enum NfeItemEntry {
    /// Referência a perfil (tem a chave `profile`).
    NfeProfileItemRef(NfeProfileItemRef),
    /// Item completo.
    NfeItem(NfeItem),
}

/// Item da nota de origem que a linha devolve (`DFeReferenciado`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeItemOrigin {
    /// Chave de acesso da nota de origem (44 dígitos), também em
    /// `references`.
    pub access_key: String,
    /// `nItem` na nota de origem (1 a 990).
    pub item: i32,
}

impl NfeItemOrigin {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(access_key: impl Into<String>, item: i32) -> Self {
        Self {
            access_key: access_key.into(),
            item,
        }
    }
}

/// Pagamento (`detPag`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfePayment {
    /// Valor, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Dados da transação, só no cartão e no PIX.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub card: Nullable<NfeCard>,
    /// Meio de pagamento (`tPag`).
    pub method: NfePaymentMethod,
}

impl NfePayment {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, method: NfePaymentMethod) -> Self {
        Self {
            amount,
            method,
            card: Nullable::Absent,
        }
    }

    /// Preenche `card`.
    #[must_use]
    #[inline]
    pub fn card(mut self, card: impl Into<Nullable<NfeCard>>) -> Self {
        self.card = card.into();
        self
    }
}

string_enum! {
    /// Meio de pagamento.
    pub enum NfePaymentMethod {
        Cash = "cash",
        CreditCard = "credit_card",
        DebitCard = "debit_card",
        FoodVoucher = "food_voucher",
        MealVoucher = "meal_voucher",
        GiftVoucher = "gift_voucher",
        Boleto = "boleto",
        Pix = "pix",
        DigitalWallet = "digital_wallet",
        None = "none",
        Other = "other",
    }
}

string_enum! {
    /// Indicador de presença do comprador.
    pub enum NfePresence {
        InPerson = "in_person",
        Internet = "internet",
        HomeDelivery = "home_delivery",
        Other = "other",
        NotApplicable = "not_applicable",
    }
}

/// Item por referência a perfil de produto. Os demais campos sobrepõem o
/// perfil só nesta linha.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeProfileItemRef {
    /// CFOP desta linha.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cfop: Nullable<String>,
    /// Código interno (`cProd`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub code: Nullable<String>,
    /// Descrição (`xProd`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    /// GTIN.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Item da nota de origem que esta linha devolve.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub origin: Nullable<NfeItemOrigin>,
    /// `profile_id` do perfil (id decimal em texto).
    pub profile: String,
    /// Quantidade (`qCom`).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Preço unitário; obrigatório quando o perfil não tem preço padrão.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
    /// Veículo novo (`veicProd`): é da unidade, não do produto.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub vehicle: Nullable<NfeVehicle>,
}

impl NfeProfileItemRef {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(profile: impl Into<String>, quantity: Decimal) -> Self {
        Self {
            profile: profile.into(),
            quantity,
            cfop: Nullable::Absent,
            code: Nullable::Absent,
            description: Nullable::Absent,
            gtin: Nullable::Absent,
            origin: Nullable::Absent,
            unit_price: Nullable::Absent,
            vehicle: Nullable::Absent,
        }
    }

    /// Preenche `cfop`.
    #[must_use]
    #[inline]
    pub fn cfop(mut self, cfop: impl Into<Nullable<String>>) -> Self {
        self.cfop = cfop.into();
        self
    }

    /// Preenche `code`.
    #[must_use]
    #[inline]
    pub fn code(mut self, code: impl Into<Nullable<String>>) -> Self {
        self.code = code.into();
        self
    }

    /// Preenche `description`.
    #[must_use]
    #[inline]
    pub fn description(mut self, description: impl Into<Nullable<String>>) -> Self {
        self.description = description.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `origin`.
    #[must_use]
    #[inline]
    pub fn origin(mut self, origin: impl Into<Nullable<NfeItemOrigin>>) -> Self {
        self.origin = origin.into();
        self
    }

    /// Preenche `unit_price`.
    #[must_use]
    #[inline]
    pub fn unit_price(mut self, unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_price = unit_price.into();
        self
    }

    /// Preenche `vehicle`.
    #[must_use]
    #[inline]
    pub fn vehicle(mut self, vehicle: impl Into<Nullable<NfeVehicle>>) -> Self {
        self.vehicle = vehicle.into();
        self
    }
}

string_enum! {
    /// Finalidade da nota.
    pub enum NfePurpose {
        Normal = "normal",
        Return = "return",
    }
}

/// Destinatário (`dest`): exatamente um de `cnpj` e `cpf`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeRecipient {
    /// Endereço.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address: Nullable<NfeAddress>,
    /// CNPJ (exclusivo com `cpf`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cnpj: Nullable<String>,
    /// CPF (exclusivo com `cnpj`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cpf: Nullable<String>,
    /// E-mail.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub email: Nullable<String>,
    /// Inscrição Estadual, só dígitos; só com `taxpayer`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ie: Nullable<String>,
    /// Indicador da IE (`indIEDest`).
    pub ie_indicator: NfeIeIndicator,
    /// Nome ou razão social.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub name: Nullable<String>,
}

impl NfeRecipient {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(ie_indicator: NfeIeIndicator) -> Self {
        Self {
            ie_indicator,
            address: Nullable::Absent,
            cnpj: Nullable::Absent,
            cpf: Nullable::Absent,
            email: Nullable::Absent,
            ie: Nullable::Absent,
            name: Nullable::Absent,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<Nullable<NfeAddress>>) -> Self {
        self.address = address.into();
        self
    }

    /// Preenche `cnpj`.
    #[must_use]
    #[inline]
    pub fn cnpj(mut self, cnpj: impl Into<Nullable<String>>) -> Self {
        self.cnpj = cnpj.into();
        self
    }

    /// Preenche `cpf`.
    #[must_use]
    #[inline]
    pub fn cpf(mut self, cpf: impl Into<Nullable<String>>) -> Self {
        self.cpf = cpf.into();
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<Nullable<String>>) -> Self {
        self.email = email.into();
        self
    }

    /// Preenche `ie`.
    #[must_use]
    #[inline]
    pub fn ie(mut self, ie: impl Into<Nullable<String>>) -> Self {
        self.ie = ie.into();
        self
    }

    /// Preenche `name`.
    #[must_use]
    #[inline]
    pub fn name(mut self, name: impl Into<Nullable<String>>) -> Self {
        self.name = name.into();
        self
    }
}

/// IBS, CBS e Seletivo informados pelo chamador (`IBSCBS`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeReforma {
    /// Base de cálculo.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// Valor da CBS.
    #[serde(with = "crate::wire::exact")]
    pub cbs_amount: Decimal,
    /// Alíquota da CBS, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub cbs_rate: Decimal,
    /// `cClassTrib` (6 dígitos).
    pub cclasstrib: String,
    /// CST do IBS/CBS.
    pub cst: String,
    /// Valor do IBS municipal.
    #[serde(with = "crate::wire::exact")]
    pub ibs_mun_amount: Decimal,
    /// Alíquota do IBS municipal, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub ibs_mun_rate: Decimal,
    /// Valor do IBS estadual.
    #[serde(with = "crate::wire::exact")]
    pub ibs_uf_amount: Decimal,
    /// Alíquota do IBS estadual, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub ibs_uf_rate: Decimal,
    /// Imposto Seletivo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub selective: Nullable<NfeSelective>,
}

impl NfeReforma {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: NfeReformaRequired) -> Self {
        Self {
            base: required.base,
            cbs_amount: required.cbs_amount,
            cbs_rate: required.cbs_rate,
            cclasstrib: required.cclasstrib,
            cst: required.cst,
            ibs_mun_amount: required.ibs_mun_amount,
            ibs_mun_rate: required.ibs_mun_rate,
            ibs_uf_amount: required.ibs_uf_amount,
            ibs_uf_rate: required.ibs_uf_rate,
            selective: Nullable::Absent,
        }
    }

    /// Preenche `selective`.
    #[must_use]
    #[inline]
    pub fn selective(mut self, selective: impl Into<Nullable<NfeSelective>>) -> Self {
        self.selective = selective.into();
        self
    }
}

/// Campos obrigatórios de [`NfeReforma`].
#[derive(Debug, Clone, PartialEq)]
pub struct NfeReformaRequired {
    /// Base de cálculo.
    pub base: Decimal,
    /// Valor da CBS.
    pub cbs_amount: Decimal,
    /// Alíquota da CBS, em percentual.
    pub cbs_rate: Decimal,
    /// `cClassTrib` (6 dígitos).
    pub cclasstrib: String,
    /// CST do IBS/CBS.
    pub cst: String,
    /// Valor do IBS municipal.
    pub ibs_mun_amount: Decimal,
    /// Alíquota do IBS municipal, em percentual.
    pub ibs_mun_rate: Decimal,
    /// Valor do IBS estadual.
    pub ibs_uf_amount: Decimal,
    /// Alíquota do IBS estadual, em percentual.
    pub ibs_uf_rate: Decimal,
}

string_enum! {
    /// Escala de produção.
    pub enum NfeScale {
        Relevant = "relevant",
        NotRelevant = "not_relevant",
    }
}

/// Imposto Seletivo (`IS`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeSelective {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// `cClassTrib` (6 dígitos).
    pub cclasstrib: String,
    /// CST.
    pub cst: String,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl NfeSelective {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        amount: Decimal,
        base: Decimal,
        cclasstrib: impl Into<String>,
        cst: impl Into<String>,
        rate: Decimal,
    ) -> Self {
        Self {
            amount,
            base,
            cclasstrib: cclasstrib.into(),
            cst: cst.into(),
            rate,
        }
    }
}

/// Valores da ST (`modBCST = 4`, MVA).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeSt {
    /// Valor da ST.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo da ST.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// FCP da ST.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub fcp: Nullable<NfeFcp>,
    /// MVA aplicada, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub mva: Decimal,
    /// Alíquota da ST, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl NfeSt {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, base: Decimal, mva: Decimal, rate: Decimal) -> Self {
        Self {
            amount,
            base,
            mva,
            rate,
            fcp: Nullable::Absent,
        }
    }

    /// Preenche `fcp`.
    #[must_use]
    #[inline]
    pub fn fcp(mut self, fcp: impl Into<Nullable<NfeFcp>>) -> Self {
        self.fcp = fcp.into();
        self
    }
}

/// `PISAliq`/`COFINSAliq`: por alíquota.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeTaxRate {
    /// Valor.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo.
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// CST.
    pub cst: String,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl NfeTaxRate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(amount: Decimal, base: Decimal, cst: impl Into<String>, rate: Decimal) -> Self {
        Self {
            amount,
            base,
            cst: cst.into(),
            rate,
        }
    }
}

/// `PISNT`/`COFINSNT`: não tributado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeTaxNotTaxed {
    /// CST.
    pub cst: String,
}

impl NfeTaxNotTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: impl Into<String>) -> Self {
        Self { cst: cst.into() }
    }
}

tagged_union! {
    /// PIS ou COFINS do item (mesma forma); `type` escolhe a variante.
    pub enum NfeTax by "type" {
        Rate(NfeTaxRate) = "rate",
        NotTaxed(NfeTaxNotTaxed) = "not_taxed",
    }
}

string_enum! {
    /// Como os grupos da Reforma entram na nota.
    pub enum NfeTaxMode {
        Informed = "informed",
        Calculated = "calculated",
    }
}

/// Unidade tributável do item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeTaxableUnit {
    /// Unidades tributáveis por unidade comercial, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub factor: Decimal,
    /// GTIN da unidade tributável (`cEANTrib`). Ausente: o da comercial.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// `uTrib`, 1 a 6 caracteres.
    pub unit: String,
}

impl NfeTaxableUnit {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(factor: Decimal, unit: impl Into<String>) -> Self {
        Self {
            factor,
            unit: unit.into(),
            gtin: Nullable::Absent,
        }
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }
}

/// Veículo novo (`veicProd`). A forma de cada tag é conferida na aceitação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfeVehicle {
    /// `cMod`: marca e modelo (tabela RENAVAM).
    pub brand_model_code: String,
    /// `lota`: lotação máxima de passageiros sentados.
    pub capacity: String,
    /// `chassi`: 17 caracteres `[A-Z0-9]`.
    pub chassis: String,
    /// `cCor`: código da cor da montadora.
    pub color_code: String,
    /// `xCor`: descrição da cor.
    pub color_name: String,
    /// `cCorDENATRAN`: cor na tabela DENATRAN.
    pub denatran_color: String,
    /// `cilin`: cilindradas.
    pub displacement: String,
    /// `nMotor`: número do motor.
    pub engine_number: String,
    /// `tpComb`: combustível (tabela RENAVAM).
    pub fuel_type: String,
    /// `pesoB`: peso bruto.
    pub gross_weight: String,
    /// `anoFab`: ano de fabricação.
    pub manufacture_year: String,
    /// `CMT`: capacidade máxima de tração, em toneladas.
    pub max_traction: String,
    /// `anoMod`: ano do modelo.
    pub model_year: String,
    /// `pesoL`: peso líquido.
    pub net_weight: String,
    /// `tpOp`: `other`, `dealer_sale`, `direct_billing` ou `direct_sale`.
    pub operation_type: String,
    /// `tpPint`: tipo de pintura.
    pub paint_type: String,
    /// `pot`: potência em CV.
    pub power: String,
    /// `tpRest`: `none`, `fiduciary_alienation`, `leasing`,
    /// `retention_of_title`, `pledge` ou `other`.
    pub restriction: String,
    /// `nSerie`: número de série.
    pub serial_number: String,
    /// `condVeic`: `finished`, `unfinished` ou `semi_finished`.
    pub vehicle_condition: String,
    /// `espVeic`: espécie (tabela RENAVAM).
    pub vehicle_species: String,
    /// `tpVeic`: tipo de veículo (tabela RENAVAM).
    pub vehicle_type: String,
    /// `VIN`: `normal` ou `remarked`.
    pub vin_condition: String,
    /// `dist`: distância entre eixos.
    pub wheelbase: String,
}

impl NfeVehicle {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: NfeVehicleRequired) -> Self {
        Self {
            brand_model_code: required.brand_model_code,
            capacity: required.capacity,
            chassis: required.chassis,
            color_code: required.color_code,
            color_name: required.color_name,
            denatran_color: required.denatran_color,
            displacement: required.displacement,
            engine_number: required.engine_number,
            fuel_type: required.fuel_type,
            gross_weight: required.gross_weight,
            manufacture_year: required.manufacture_year,
            max_traction: required.max_traction,
            model_year: required.model_year,
            net_weight: required.net_weight,
            operation_type: required.operation_type,
            paint_type: required.paint_type,
            power: required.power,
            restriction: required.restriction,
            serial_number: required.serial_number,
            vehicle_condition: required.vehicle_condition,
            vehicle_species: required.vehicle_species,
            vehicle_type: required.vehicle_type,
            vin_condition: required.vin_condition,
            wheelbase: required.wheelbase,
        }
    }
}

/// Campos obrigatórios de [`NfeVehicle`].
#[derive(Debug, Clone, PartialEq)]
pub struct NfeVehicleRequired {
    /// `cMod`: marca e modelo (tabela RENAVAM).
    pub brand_model_code: String,
    /// `lota`: lotação máxima de passageiros sentados.
    pub capacity: String,
    /// `chassi`: 17 caracteres `[A-Z0-9]`.
    pub chassis: String,
    /// `cCor`: código da cor da montadora.
    pub color_code: String,
    /// `xCor`: descrição da cor.
    pub color_name: String,
    /// `cCorDENATRAN`: cor na tabela DENATRAN.
    pub denatran_color: String,
    /// `cilin`: cilindradas.
    pub displacement: String,
    /// `nMotor`: número do motor.
    pub engine_number: String,
    /// `tpComb`: combustível (tabela RENAVAM).
    pub fuel_type: String,
    /// `pesoB`: peso bruto.
    pub gross_weight: String,
    /// `anoFab`: ano de fabricação.
    pub manufacture_year: String,
    /// `CMT`: capacidade máxima de tração, em toneladas.
    pub max_traction: String,
    /// `anoMod`: ano do modelo.
    pub model_year: String,
    /// `pesoL`: peso líquido.
    pub net_weight: String,
    /// `tpOp`: `other`, `dealer_sale`, `direct_billing` ou `direct_sale`.
    pub operation_type: String,
    /// `tpPint`: tipo de pintura.
    pub paint_type: String,
    /// `pot`: potência em CV.
    pub power: String,
    /// `tpRest`: `none`, `fiduciary_alienation`, `leasing`,
    /// `retention_of_title`, `pledge` ou `other`.
    pub restriction: String,
    /// `nSerie`: número de série.
    pub serial_number: String,
    /// `condVeic`: `finished`, `unfinished` ou `semi_finished`.
    pub vehicle_condition: String,
    /// `espVeic`: espécie (tabela RENAVAM).
    pub vehicle_species: String,
    /// `tpVeic`: tipo de veículo (tabela RENAVAM).
    pub vehicle_type: String,
    /// `VIN`: `normal` ou `remarked`.
    pub vin_condition: String,
    /// `dist`: distância entre eixos.
    pub wheelbase: String,
}

/// Endereço nacional do tomador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseAddress {
    /// CEP, 8 dígitos.
    pub cep: String,
    /// Complemento.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// Bairro.
    pub district: String,
    /// Código IBGE do município (7 dígitos).
    pub municipality: String,
    /// Número.
    pub number: String,
    /// Logradouro.
    pub street: String,
}

impl NfseAddress {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        cep: impl Into<String>,
        district: impl Into<String>,
        municipality: impl Into<String>,
        number: impl Into<String>,
        street: impl Into<String>,
    ) -> Self {
        Self {
            cep: cep.into(),
            district: district.into(),
            municipality: municipality.into(),
            number: number.into(),
            street: street.into(),
            complement: Nullable::Absent,
        }
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }
}

/// Valores por esfera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseApproxTotalAmounts {
    /// Federal.
    #[serde(with = "crate::wire::exact")]
    pub federal: Decimal,
    /// Municipal.
    #[serde(with = "crate::wire::exact")]
    pub municipal: Decimal,
    /// Estadual.
    #[serde(with = "crate::wire::exact")]
    pub state: Decimal,
}

impl NfseApproxTotalAmounts {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(federal: Decimal, municipal: Decimal, state: Decimal) -> Self {
        Self {
            federal,
            municipal,
            state,
        }
    }
}

/// Percentuais por esfera.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseApproxTotalPercent {
    /// Federal.
    #[serde(with = "crate::wire::exact")]
    pub federal: Decimal,
    /// Municipal.
    #[serde(with = "crate::wire::exact")]
    pub municipal: Decimal,
    /// Estadual.
    #[serde(with = "crate::wire::exact")]
    pub state: Decimal,
}

impl NfseApproxTotalPercent {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(federal: Decimal, municipal: Decimal, state: Decimal) -> Self {
        Self {
            federal,
            municipal,
            state,
        }
    }
}

/// Não informado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct NfseApproxTotalNotInformed {}

impl NfseApproxTotalNotInformed {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {}
    }
}

/// Percentual do Simples Nacional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseApproxTotalSimplesPercent {
    /// Percentual.
    #[serde(with = "crate::wire::exact")]
    pub percent: Decimal,
}

impl NfseApproxTotalSimplesPercent {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(percent: Decimal) -> Self {
        Self { percent }
    }
}

tagged_union! {
    /// Total aproximado dos tributos.
    pub enum NfseApproxTotal by "kind" {
        Amounts(NfseApproxTotalAmounts) = "amounts",
        Percent(NfseApproxTotalPercent) = "percent",
        NotInformed(NfseApproxTotalNotInformed) = "not_informed",
        SimplesPercent(NfseApproxTotalSimplesPercent) = "simples_percent",
    }
}

/// Retenções federais, decimais em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct NfseFederal {
    /// CSLL.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub csll: Nullable<Decimal>,
    /// IRRF.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub income_tax: Nullable<Decimal>,
    /// Contribuição previdenciária retida.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub social_security: Nullable<Decimal>,
}

impl NfseFederal {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            csll: Nullable::Absent,
            income_tax: Nullable::Absent,
            social_security: Nullable::Absent,
        }
    }

    /// Preenche `csll`.
    #[must_use]
    #[inline]
    pub fn csll(mut self, csll: impl Into<Nullable<Decimal>>) -> Self {
        self.csll = csll.into();
        self
    }

    /// Preenche `income_tax`.
    #[must_use]
    #[inline]
    pub fn income_tax(mut self, income_tax: impl Into<Nullable<Decimal>>) -> Self {
        self.income_tax = income_tax.into();
        self
    }

    /// Preenche `social_security`.
    #[must_use]
    #[inline]
    pub fn social_security(mut self, social_security: impl Into<Nullable<Decimal>>) -> Self {
        self.social_security = social_security.into();
        self
    }
}

string_enum! {
    /// Tipo de imunidade do ISSQN.
    pub enum NfseImmunity {
        Reciprocal = "reciprocal",
        Religious = "religious",
        NonProfit = "non_profit",
        Press = "press",
        BrazilianMusic = "brazilian_music",
    }
}

/// Operação tributável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct NfseIssqnTaxable {}

impl NfseIssqnTaxable {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {}
    }
}

/// Imunidade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseIssqnImmune {
    /// Tipo de imunidade.
    pub immunity: NfseImmunity,
}

impl NfseIssqnImmune {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(immunity: NfseImmunity) -> Self {
        Self { immunity }
    }
}

/// Não incidência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct NfseIssqnNonIncidence {}

impl NfseIssqnNonIncidence {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {}
    }
}

tagged_union! {
    /// Tributação do ISSQN.
    pub enum NfseIssqn by "taxation" {
        Taxable(NfseIssqnTaxable) = "taxable",
        Immune(NfseIssqnImmune) = "immune",
        NonIncidence(NfseIssqnNonIncidence) = "non_incidence",
    }
}

/// Pedido da NFS-e Nacional. Série e número não entram aqui.
///
/// Nota "livre": não há catálogo nem cadastro de produto. O valor, a
/// descrição e o código do serviço vão no próprio pedido, nota a nota.
/// Guia de integração:.
///
/// Regras conferidas antes de reservar número (recusa volta em 422):
/// `service_value` maior que zero e com até 2 casas; `national_code` com 6
/// dígitos; `municipal_code` com 3; `nbs` com 9; descrição de 1 a 2000
/// caracteres; `issqn_rate` até 5 e proibida para MEI, regime especial ou
/// serviço não tributável; `competence` não pode ser depois de `issued_at`;
/// ME/EPP não usa `approx_total.kind = not_informed`; prestador fora do
/// Simples manda `amounts` ou `percent`; MEI não usa `simples_percent`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseIssuePayload {
    /// Total aproximado dos tributos; `kind` escolhe a variante.
    pub approx_total: NfseApproxTotal,
    /// `dCompet`, `AAAA-MM-DD`. Ausente: o dia do `dhEmi`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub competence: Nullable<String>,
    /// Retenções federais.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub federal: Nullable<NfseFederal>,
    /// Tributação do ISSQN; `taxation` escolhe a variante.
    pub issqn: NfseIssqn,
    /// Alíquota do ISSQN, em percentual.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub issqn_rate: Nullable<Decimal>,
    /// `dhEmi`, RFC 3339. Ausente: agora, em Brasília.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub issued_at: Nullable<String>,
    /// Inscrição municipal do prestador (`prest.IM`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipal_registration: Nullable<String>,
    /// E-mail do prestador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub provider_email: Nullable<String>,
    /// Serviço prestado.
    pub service: NfseService,
    /// Valor do serviço, decimal em texto.
    #[serde(with = "crate::wire::exact")]
    pub service_value: Decimal,
    /// `regApTribSN` (1, 2 ou 3), obrigatório para ME/EPP no Simples.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub simples_apuracao: Nullable<i32>,
    /// `regEspTrib`. Ausente: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_regime: Option<i32>,
    /// Substituição: a nota nova substitui uma NFS-e autorizada do mesmo
    /// prestador e ambiente. Autorizada a nova, a original passa a
    /// `substituted`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub substitutes: Nullable<NfseSubstitutes>,
    /// Tomador.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub taker: Nullable<NfseTaker>,
    /// Retenção do ISSQN. Ausente: `not_withheld`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withholding: Option<NfseWithholding>,
}

impl NfseIssuePayload {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        approx_total: NfseApproxTotal,
        issqn: NfseIssqn,
        service: NfseService,
        service_value: Decimal,
    ) -> Self {
        Self {
            approx_total,
            issqn,
            service,
            service_value,
            competence: Nullable::Absent,
            federal: Nullable::Absent,
            issqn_rate: Nullable::Absent,
            issued_at: Nullable::Absent,
            municipal_registration: Nullable::Absent,
            provider_email: Nullable::Absent,
            simples_apuracao: Nullable::Absent,
            special_regime: None,
            substitutes: Nullable::Absent,
            taker: Nullable::Absent,
            withholding: None,
        }
    }

    /// Preenche `competence`.
    #[must_use]
    #[inline]
    pub fn competence(mut self, competence: impl Into<Nullable<String>>) -> Self {
        self.competence = competence.into();
        self
    }

    /// Preenche `federal`.
    #[must_use]
    #[inline]
    pub fn federal(mut self, federal: impl Into<Nullable<NfseFederal>>) -> Self {
        self.federal = federal.into();
        self
    }

    /// Preenche `issqn_rate`.
    #[must_use]
    #[inline]
    pub fn issqn_rate(mut self, issqn_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.issqn_rate = issqn_rate.into();
        self
    }

    /// Preenche `issued_at`.
    #[must_use]
    #[inline]
    pub fn issued_at(mut self, issued_at: impl Into<Nullable<String>>) -> Self {
        self.issued_at = issued_at.into();
        self
    }

    /// Preenche `municipal_registration`.
    #[must_use]
    #[inline]
    pub fn municipal_registration(
        mut self,
        municipal_registration: impl Into<Nullable<String>>,
    ) -> Self {
        self.municipal_registration = municipal_registration.into();
        self
    }

    /// Preenche `provider_email`.
    #[must_use]
    #[inline]
    pub fn provider_email(mut self, provider_email: impl Into<Nullable<String>>) -> Self {
        self.provider_email = provider_email.into();
        self
    }

    /// Preenche `simples_apuracao`.
    #[must_use]
    #[inline]
    pub fn simples_apuracao(mut self, simples_apuracao: impl Into<Nullable<i32>>) -> Self {
        self.simples_apuracao = simples_apuracao.into();
        self
    }

    /// Preenche `special_regime`.
    #[must_use]
    #[inline]
    pub fn special_regime(mut self, special_regime: i32) -> Self {
        self.special_regime = Some(special_regime);
        self
    }

    /// Preenche `substitutes`.
    #[must_use]
    #[inline]
    pub fn substitutes(mut self, substitutes: impl Into<Nullable<NfseSubstitutes>>) -> Self {
        self.substitutes = substitutes.into();
        self
    }

    /// Preenche `taker`.
    #[must_use]
    #[inline]
    pub fn taker(mut self, taker: impl Into<Nullable<NfseTaker>>) -> Self {
        self.taker = taker.into();
        self
    }

    /// Preenche `withholding`.
    #[must_use]
    #[inline]
    pub fn withholding(mut self, withholding: NfseWithholding) -> Self {
        self.withholding = Some(withholding);
        self
    }
}

/// Serviço prestado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseService {
    /// Descrição do serviço.
    pub description: String,
    /// Código de tributação municipal (`cTribMun`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipal_code: Nullable<String>,
    /// Código de tributação nacional (`cTribNac`).
    pub national_code: String,
    /// NBS.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub nbs: Nullable<String>,
    /// Município da prestação (código IBGE).
    pub place_of_service: String,
}

impl NfseService {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        description: impl Into<String>,
        national_code: impl Into<String>,
        place_of_service: impl Into<String>,
    ) -> Self {
        Self {
            description: description.into(),
            national_code: national_code.into(),
            place_of_service: place_of_service.into(),
            municipal_code: Nullable::Absent,
            nbs: Nullable::Absent,
        }
    }

    /// Preenche `municipal_code`.
    #[must_use]
    #[inline]
    pub fn municipal_code(mut self, municipal_code: impl Into<Nullable<String>>) -> Self {
        self.municipal_code = municipal_code.into();
        self
    }

    /// Preenche `nbs`.
    #[must_use]
    #[inline]
    pub fn nbs(mut self, nbs: impl Into<Nullable<String>>) -> Self {
        self.nbs = nbs.into();
        self
    }
}

/// Grupo `subst` da DPS. A chave de acesso da original é lida pela API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseSubstitutes {
    /// Id da NFS-e substituída.
    pub invoice_id: String,
    /// `xMotivo` (15-255 caracteres), obrigatório com o código 99.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub motive: Nullable<String>,
    /// `cMotivo`: 1 desenquadramento do Simples, 2 enquadramento no Simples,
    /// 3 inclusão retroativa de imunidade ou isenção, 4 exclusão retroativa
    /// de imunidade ou isenção, 5 rejeição pelo tomador, 99 outros.
    pub reason: i32,
}

impl NfseSubstitutes {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(invoice_id: impl Into<String>, reason: i32) -> Self {
        Self {
            invoice_id: invoice_id.into(),
            reason,
            motive: Nullable::Absent,
        }
    }

    /// Preenche `motive`.
    #[must_use]
    #[inline]
    pub fn motive(mut self, motive: impl Into<Nullable<String>>) -> Self {
        self.motive = motive.into();
        self
    }
}

/// Tomador do serviço: CNPJ ou CPF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NfseTaker {
    /// Endereço.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub address: Nullable<NfseAddress>,
    /// CNPJ.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cnpj: Nullable<String>,
    /// CPF.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cpf: Nullable<String>,
    /// E-mail.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub email: Nullable<String>,
    /// Inscrição municipal.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipal_registration: Nullable<String>,
    /// Nome ou razão social.
    pub name: String,
    /// Telefone.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub phone: Nullable<String>,
}

impl NfseTaker {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            address: Nullable::Absent,
            cnpj: Nullable::Absent,
            cpf: Nullable::Absent,
            email: Nullable::Absent,
            municipal_registration: Nullable::Absent,
            phone: Nullable::Absent,
        }
    }

    /// Preenche `address`.
    #[must_use]
    #[inline]
    pub fn address(mut self, address: impl Into<Nullable<NfseAddress>>) -> Self {
        self.address = address.into();
        self
    }

    /// Preenche `cnpj`.
    #[must_use]
    #[inline]
    pub fn cnpj(mut self, cnpj: impl Into<Nullable<String>>) -> Self {
        self.cnpj = cnpj.into();
        self
    }

    /// Preenche `cpf`.
    #[must_use]
    #[inline]
    pub fn cpf(mut self, cpf: impl Into<Nullable<String>>) -> Self {
        self.cpf = cpf.into();
        self
    }

    /// Preenche `email`.
    #[must_use]
    #[inline]
    pub fn email(mut self, email: impl Into<Nullable<String>>) -> Self {
        self.email = email.into();
        self
    }

    /// Preenche `municipal_registration`.
    #[must_use]
    #[inline]
    pub fn municipal_registration(
        mut self,
        municipal_registration: impl Into<Nullable<String>>,
    ) -> Self {
        self.municipal_registration = municipal_registration.into();
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<Nullable<String>>) -> Self {
        self.phone = phone.into();
        self
    }
}

string_enum! {
    /// Retenção do ISSQN.
    pub enum NfseWithholding {
        NotWithheld = "not_withheld",
        ByTaker = "by_taker",
    }
}

/// Corpo de `POST /v1/fiscal/tax/preview`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewTaxesBody {
    /// Mês da competência (1..=12).
    pub competence_month: i32,
    /// Ano da competência (decide a vigência das alíquotas).
    pub competence_year: i32,
    /// Destinatário é consumidor final.
    pub dest_is_final_consumer: bool,
    /// Destinatário é contribuinte.
    pub dest_is_taxpayer: bool,
    /// Código IBGE do município de **destino** (7 dígitos). Decide a parcela
    /// **municipal** do IBS.
    ///
    /// Ausente cai para a alíquota do estado - o que hoje dá o mesmo número e
    /// deixa de dar quando o primeiro município fixar a sua.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub dest_municipality_code: Nullable<String>,
    /// UF do destinatário (destino) - 2 letras. Decide a parcela **estadual**
    /// do IBS.
    pub dest_uf: String,
    /// Regime do emitente: `mei` | `simples` | `presumido` | `real`.
    pub emitter_regime: String,
    /// UF do emitente (origem) - 2 letras.
    pub emitter_uf: String,
    /// Itens da operação (ao menos um).
    pub items: Vec<TaxItemBody>,
}

impl PreviewTaxesBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: PreviewTaxesBodyRequired) -> Self {
        Self {
            competence_month: required.competence_month,
            competence_year: required.competence_year,
            dest_is_final_consumer: required.dest_is_final_consumer,
            dest_is_taxpayer: required.dest_is_taxpayer,
            dest_uf: required.dest_uf,
            emitter_regime: required.emitter_regime,
            emitter_uf: required.emitter_uf,
            items: required.items,
            dest_municipality_code: Nullable::Absent,
        }
    }

    /// Preenche `dest_municipality_code`.
    #[must_use]
    #[inline]
    pub fn dest_municipality_code(
        mut self,
        dest_municipality_code: impl Into<Nullable<String>>,
    ) -> Self {
        self.dest_municipality_code = dest_municipality_code.into();
        self
    }
}

/// Campos obrigatórios de [`PreviewTaxesBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewTaxesBodyRequired {
    /// Mês da competência (1..=12).
    pub competence_month: i32,
    /// Ano da competência (decide a vigência das alíquotas).
    pub competence_year: i32,
    /// Destinatário é consumidor final.
    pub dest_is_final_consumer: bool,
    /// Destinatário é contribuinte.
    pub dest_is_taxpayer: bool,
    /// UF do destinatário (destino) - 2 letras. Decide a parcela **estadual**
    /// do IBS.
    pub dest_uf: String,
    /// Regime do emitente: `mei` | `simples` | `presumido` | `real`.
    pub emitter_regime: String,
    /// UF do emitente (origem) - 2 letras.
    pub emitter_uf: String,
    /// Itens da operação (ao menos um).
    pub items: Vec<TaxItemBody>,
}

/// Perfil fiscal de produto (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductProfileDto {
    /// Arquivado.
    pub archived: bool,
    /// `cBenef` (vazio = sem código).
    pub benefit_code: String,
    /// `cClassTrib` do IBS e da CBS (vazio = sem classificação).
    pub cclasstrib: String,
    /// `cClassTribIS` (vazio = fora do Imposto Seletivo).
    pub cclasstrib_is: String,
    /// CEST (vazio = sem CEST).
    pub cest: String,
    /// CFOP.
    pub cfop: String,
    /// `cProd`.
    pub code: String,
    /// Grupo COFINS (JSON string).
    pub cofins_json: String,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// `xProd`.
    pub description: String,
    /// `EXTIPI` (vazio = sem exceção).
    pub extipi: String,
    /// GTIN (vazio = SEM GTIN).
    pub gtin: String,
    /// Grupo ICMS (JSON string).
    pub icms_json: String,
    /// Snowflake da versão (id físico da linha).
    pub id: String,
    /// Grupo IPI (JSON string; vazio = sem IPI).
    pub ipi_json: String,
    /// CNPJ do fabricante (só com `not_relevant`).
    pub manufacturer_cnpj: String,
    /// Nome de exibição.
    pub name: String,
    /// NCM.
    pub ncm: String,
    /// Grupo PIS (JSON string).
    pub pis_json: String,
    /// Identidade estável do perfil (constante entre versões).
    pub profile_id: String,
    /// Escala de produção: `relevant`, `not_relevant` ou vazio.
    pub scale: String,
    /// Unidades tributáveis por comercial (vazio sem `taxable_unit`).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub taxable_factor: Option<Decimal>,
    /// GTIN da unidade tributável (vazio = o mesmo da comercial).
    pub taxable_gtin: String,
    /// Unidade tributável (vazio = a mesma da comercial).
    pub taxable_unit: String,
    /// Unidade.
    pub unit: String,
    /// Preço default (decimal string; vazio = sem default).
    #[serde(default, with = "crate::wire::decimal_or_empty")]
    pub unit_price: Option<Decimal>,
    /// Versão corrente.
    pub version: i32,
}

/// Lista paginada de perfis (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProductProfilesListDto {
    /// Perfis (versões correntes, não arquivadas) da página.
    pub items: Vec<ProductProfileDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ProductProfilesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ProductProfilesListDto {
    type Item = ProductProfileDto;
    fn into_items(self) -> Vec<ProductProfileDto> {
        self.items
    }
}

/// `icms_json` do perfil: o objeto, ou o mesmo objeto como texto JSON (forma
/// antiga, ainda aceita).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(untagged)]
pub enum ProfileIcmsGroup {
    /// O grupo como objeto.
    ProfileIcmsTemplate(ProfileIcmsTemplate),
    /// O grupo como texto JSON.
    Text(String),
}

/// `ICMSSN102`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIcmsTemplateSimplesNacional {
    /// CSOSN.
    pub csosn: i32,
    /// Origem da mercadoria.
    pub origin: i32,
}

impl ProfileIcmsTemplateSimplesNacional {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(csosn: i32, origin: i32) -> Self {
        Self { csosn, origin }
    }
}

/// `ICMS00`. Sem `rate`, a alíquota sai da tabela por UF do tenant;
/// `fcp_rate` só com `rate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIcmsTemplateFullyTaxed {
    /// Alíquota do FCP, em percentual.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub fcp_rate: Nullable<Decimal>,
    /// Origem da mercadoria.
    pub origin: i32,
    /// Alíquota, em percentual.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub rate: Nullable<Decimal>,
}

impl ProfileIcmsTemplateFullyTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: i32) -> Self {
        Self {
            origin,
            fcp_rate: Nullable::Absent,
            rate: Nullable::Absent,
        }
    }

    /// Preenche `fcp_rate`.
    #[must_use]
    #[inline]
    pub fn fcp_rate(mut self, fcp_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.fcp_rate = fcp_rate.into();
        self
    }

    /// Preenche `rate`.
    #[must_use]
    #[inline]
    pub fn rate(mut self, rate: impl Into<Nullable<Decimal>>) -> Self {
        self.rate = rate.into();
        self
    }
}

/// `ICMS40`: CST 40, 41 ou 50.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIcmsTemplateNotTaxed {
    /// CST.
    pub cst: i32,
    /// Origem da mercadoria.
    pub origin: i32,
}

impl ProfileIcmsTemplateNotTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: i32, origin: i32) -> Self {
        Self { cst, origin }
    }
}

/// ICMS-ST por MVA (`ICMS10` ou `ICMSSN202`); exige `cest` no perfil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIcmsTemplateSubstitution {
    /// MVA original por UF de destino (`{"SP": "40.00"}`).
    #[serde(with = "crate::wire::exact")]
    pub mva: BTreeMap<String, Decimal>,
    /// Origem da mercadoria.
    pub origin: i32,
}

impl ProfileIcmsTemplateSubstitution {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(mva: BTreeMap<String, Decimal>, origin: i32) -> Self {
        Self { mva, origin }
    }
}

/// ST recolhida antes (`ICMS60` ou `ICMSSN500`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIcmsTemplateSubstitutionCharged {
    /// Origem da mercadoria.
    pub origin: i32,
}

impl ProfileIcmsTemplateSubstitutionCharged {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(origin: i32) -> Self {
        Self { origin }
    }
}

tagged_union! {
    /// ICMS do perfil: tratamento e alíquota, sem valor (a base é da linha).
    pub enum ProfileIcmsTemplate by "type" {
        SimplesNacional(ProfileIcmsTemplateSimplesNacional) = "simples_nacional",
        FullyTaxed(ProfileIcmsTemplateFullyTaxed) = "fully_taxed",
        NotTaxed(ProfileIcmsTemplateNotTaxed) = "not_taxed",
        Substitution(ProfileIcmsTemplateSubstitution) = "substitution",
        SubstitutionCharged(ProfileIcmsTemplateSubstitutionCharged) = "substitution_charged",
    }
}

/// `ipi_json` do perfil: o objeto, ou o mesmo objeto como texto JSON (forma
/// antiga, ainda aceita).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(untagged)]
pub enum ProfileIpiGroup {
    /// O grupo como objeto.
    ProfileIpiTemplate(ProfileIpiTemplate),
    /// O grupo como texto JSON.
    Text(String),
}

/// `IPITrib` (CST 00, 49, 50, 99).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIpiTemplateTaxed {
    /// CST.
    pub cst: String,
    /// Enquadramento (`cEnq`, 3 dígitos).
    pub enq: String,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl ProfileIpiTemplateTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: impl Into<String>, enq: impl Into<String>, rate: Decimal) -> Self {
        Self {
            cst: cst.into(),
            enq: enq.into(),
            rate,
        }
    }
}

/// `IPINT` (CST 01 a 05, 51 a 55).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileIpiTemplateNotTaxed {
    /// CST.
    pub cst: String,
    /// Enquadramento (`cEnq`, 3 dígitos).
    pub enq: String,
}

impl ProfileIpiTemplateNotTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: impl Into<String>, enq: impl Into<String>) -> Self {
        Self {
            cst: cst.into(),
            enq: enq.into(),
        }
    }
}

tagged_union! {
    /// IPI do perfil: tratamento, enquadramento e alíquota.
    pub enum ProfileIpiTemplate by "type" {
        Taxed(ProfileIpiTemplateTaxed) = "taxed",
        NotTaxed(ProfileIpiTemplateNotTaxed) = "not_taxed",
    }
}

/// `pis_json`/`cofins_json` do perfil: o objeto, ou o mesmo objeto como texto
/// JSON (forma antiga, ainda aceita).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)]
#[serde(untagged)]
pub enum ProfileTaxGroup {
    /// O grupo como objeto.
    ProfileTaxTemplate(ProfileTaxTemplate),
    /// O grupo como texto JSON.
    Text(String),
}

/// `PISAliq`/`COFINSAliq`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileTaxTemplateRate {
    /// CST.
    pub cst: String,
    /// Alíquota, em percentual.
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
}

impl ProfileTaxTemplateRate {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: impl Into<String>, rate: Decimal) -> Self {
        Self {
            cst: cst.into(),
            rate,
        }
    }
}

/// `PISNT`/`COFINSNT`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProfileTaxTemplateNotTaxed {
    /// CST.
    pub cst: String,
}

impl ProfileTaxTemplateNotTaxed {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cst: impl Into<String>) -> Self {
        Self { cst: cst.into() }
    }
}

tagged_union! {
    /// PIS ou COFINS do perfil: só a alíquota.
    pub enum ProfileTaxTemplate by "type" {
        Rate(ProfileTaxTemplateRate) = "rate",
        NotTaxed(ProfileTaxTemplateNotTaxed) = "not_taxed",
    }
}

/// De onde veio cada alíquota - o que torna o cálculo auditável.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProvenanceEntryDto {
    /// `reference_rate` | `is_item`.
    pub source: String,
    /// Qual tributo.
    pub tribute: String,
    /// Id da versão da fonte oficial usada (imutável).
    pub version_id: String,
}

/// Corpo de `PUT /v1/fiscal/icms-uf-rates`: grava uma linha. A mesma
/// (`uf`, `valid_from`) troca a anterior.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PutIcmsUfRateBody {
    /// Base do DIFAL da UF: `single` (default) ou `double`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub difal_base: Nullable<String>,
    /// FCP em pontos percentuais (decimal string). Ausente = `0`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub fcp_rate: Nullable<Decimal>,
    /// Alíquota interna **sem** o FCP, em pontos percentuais (decimal string, `"18.00"`).
    #[serde(with = "crate::wire::exact")]
    pub internal_rate: Decimal,
    /// Sigla da UF, maiúsculas (`SP`).
    pub uf: String,
    /// Primeiro dia em que a linha vale, `YYYY-MM-DD`.
    pub valid_from: String,
}

impl PutIcmsUfRateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        internal_rate: Decimal,
        uf: impl Into<String>,
        valid_from: impl Into<String>,
    ) -> Self {
        Self {
            internal_rate,
            uf: uf.into(),
            valid_from: valid_from.into(),
            difal_base: Nullable::Absent,
            fcp_rate: Nullable::Absent,
        }
    }

    /// Preenche `difal_base`.
    #[must_use]
    #[inline]
    pub fn difal_base(mut self, difal_base: impl Into<Nullable<String>>) -> Self {
        self.difal_base = difal_base.into();
        self
    }

    /// Preenche `fcp_rate`.
    #[must_use]
    #[inline]
    pub fn fcp_rate(mut self, fcp_rate: impl Into<Nullable<Decimal>>) -> Self {
        self.fcp_rate = fcp_rate.into();
        self
    }
}

/// Corpo de `PUT /v1/fiscal/tax/settings`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PutTaxSettingsBody {
    /// Ligar (`true`) ou desligar (`false`) o motor.
    pub beta_enabled: bool,
    /// `tenant` (default) | `organization`. O escopo `organization` sempre se
    /// refere à organização **da sessão** - não há como configurar outra.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scope: Nullable<String>,
    /// Versão do aviso de risco exibido. **Obrigatória ao ligar**: é o que faz o
    /// registro provar *o que* foi aceito, e não só que houve um clique.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub terms_version: Nullable<String>,
}

impl PutTaxSettingsBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(beta_enabled: bool) -> Self {
        Self {
            beta_enabled,
            scope: Nullable::Absent,
            terms_version: Nullable::Absent,
        }
    }

    /// Preenche `scope`.
    #[must_use]
    #[inline]
    pub fn scope(mut self, scope: impl Into<Nullable<String>>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Preenche `terms_version`.
    #[must_use]
    #[inline]
    pub fn terms_version(mut self, terms_version: impl Into<Nullable<String>>) -> Self {
        self.terms_version = terms_version.into();
        self
    }
}

/// Resposta de `POST /v1/fiscal/documents/{id}/reconcile`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReconcileDocumentDto {
    /// O que foi feito: `already_settled` (a SEFAZ confirmou o que já estava
    /// gravado), `settled` (o estado local foi acertado), `not_found_at_sefaz`
    /// (a nota nunca chegou - retransmitir é seguro) ou `inconclusive` (a
    /// resposta não decide nada; o estado ficou intocado de propósito).
    pub action: String,
    /// O documento como ficou depois da reconciliação.
    pub document: FiscalDocumentDto,
    /// `cStat` do **documento** (dentro do protocolo), quando há protocolo.
    /// Difere do anterior justamente nos casos que importam: uma denegação
    /// responde `110` na consulta e `302` no protocolo. Ausente = `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_status_code: Option<i32>,
    /// `cStat` da **consulta** - é ele que classifica a situação.
    pub query_status_code: i32,
    /// `xMotivo` correspondente, como a SEFAZ o devolveu.
    pub query_status_reason: String,
}

/// Uma classificação tributária oficial do IBS e da CBS (`cClassTrib`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReformClassificationDto {
    /// Percentual de redução da alíquota da CBS (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub cbs_reduction: Decimal,
    /// `cClassTrib`, 6 dígitos.
    pub code: String,
    /// CST do IBS e da CBS, 3 dígitos.
    pub cst: String,
    /// Nome oficial do CST (ex.: "Alíquota reduzida").
    pub cst_name: String,
    /// Percentual de redução da alíquota do IBS (decimal em texto).
    #[serde(with = "crate::wire::exact")]
    pub ibs_reduction: Decimal,
    /// Descrição oficial completa.
    pub name: String,
    /// Aceito em NFC-e.
    pub nfce: bool,
    /// Aceito em NF-e.
    pub nfe: bool,
    /// Descrição reduzida oficial.
    pub short_name: String,
}

/// Página da tabela oficial (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReformClassificationsDto {
    /// Classificações da página, em ordem de código.
    pub items: Vec<ReformClassificationDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ReformClassificationsDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReformClassificationsDto {
    type Item = ReformClassificationDto;
    fn into_items(self) -> Vec<ReformClassificationDto> {
        self.items
    }
}

/// Uma nota do livro com o que ela destacou. Valores são decimal em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReformLedgerDocumentDto {
    /// Chave de acesso (vazia quando a nota ainda não tem).
    pub access_key: String,
    /// Soma da base (`vBC`).
    #[serde(with = "crate::wire::exact")]
    pub base_amount: Decimal,
    /// Soma da CBS.
    #[serde(with = "crate::wire::exact")]
    pub cbs_amount: Decimal,
    /// Destinatário (emitida) ou fornecedor (recebida), só dígitos.
    pub counterparty_document: String,
    /// Nome da contraparte.
    pub counterparty_name: String,
    /// Algum item traz os grupos da Reforma.
    pub has_groups: bool,
    /// IBS total.
    #[serde(with = "crate::wire::exact")]
    pub ibs_amount: Decimal,
    /// Soma da parcela municipal do IBS.
    #[serde(with = "crate::wire::exact")]
    pub ibs_mun_amount: Decimal,
    /// Soma da parcela estadual do IBS.
    #[serde(with = "crate::wire::exact")]
    pub ibs_uf_amount: Decimal,
    /// Id do documento na sua origem.
    pub id: String,
    /// Soma do Imposto Seletivo.
    #[serde(with = "crate::wire::exact")]
    pub is_amount: Decimal,
    /// Emissão (RFC 3339; `null` quando a nota não traz a data).
    pub issued_at: Option<DateTime<Utc>>,
    /// Modelo: `nfe` (55) ou `nfce` (65), o mesmo formato das notas; vazio na nota recebida.
    pub model: String,
    /// Número; 0 na nota recebida.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// Série; 0 na nota recebida.
    pub series: i32,
    /// `outbound` | `outbound_return` | `own_inbound` | `received` |
    /// `received_return`.
    pub side: String,
    /// `issued` | `received`.
    pub source: String,
}

/// Página de notas do livro (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReformLedgerDocumentsDto {
    /// Notas da página, mais recente primeiro.
    pub items: Vec<ReformLedgerDocumentDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ReformLedgerDocumentsDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ReformLedgerDocumentsDto {
    type Item = ReformLedgerDocumentDto;
    fn into_items(self) -> Vec<ReformLedgerDocumentDto> {
        self.items
    }
}

/// O livro de CBS e IBS de um emitente num mês e num ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReformLedgerDto {
    /// CBS declarada nas entradas.
    #[serde(with = "crate::wire::exact")]
    pub cbs_credit: Decimal,
    /// CBS destacada nas saídas e nas devoluções emitidas.
    #[serde(with = "crate::wire::exact")]
    pub cbs_debit: Decimal,
    /// CNPJ do emitente.
    pub emitter_cnpj: String,
    /// Ambiente dos documentos somados.
    pub environment: String,
    /// `true` quando há nota sem os grupos ou recebida só como resumo.
    pub has_gaps: bool,
    /// IBS declarado nas entradas.
    #[serde(with = "crate::wire::exact")]
    pub ibs_credit: Decimal,
    /// IBS destacado nas saídas e nas devoluções emitidas.
    #[serde(with = "crate::wire::exact")]
    pub ibs_debit: Decimal,
    /// Competência (`AAAA-MM`).
    pub month: String,
    /// Notas de saída autorizadas de finalidade normal. Cancelada não entra.
    pub outbound: ReformLedgerSideDto,
    /// Notas de devolução emitidas: o destaque estorna crédito e soma como débito.
    pub outbound_returns: ReformLedgerSideDto,
    /// Notas de entrada emitidas pelo próprio emitente.
    pub own_inbound: ReformLedgerSideDto,
    /// Notas completas recebidas, de finalidade que não é devolução: o que os
    /// fornecedores declararam.
    pub received: ReformLedgerSideDto,
    /// Devoluções recebidas (`finNFe=4` na nota do cliente): estornam o débito
    /// da venda devolvida e somam no crédito declarado.
    pub received_returns: ReformLedgerSideDto,
    /// Notas recebidas só como resumo, com itens ainda desconhecidos.
    #[serde(with = "crate::wire::exact")]
    pub received_summaries: i64,
}

/// Soma de um conjunto de documentos do mês. Valores são decimal em texto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReformLedgerSideDto {
    /// Soma da base de cálculo do IBS e da CBS (`vBC`).
    #[serde(with = "crate::wire::exact")]
    pub base_amount: Decimal,
    /// Soma da CBS (`vCBS`).
    #[serde(with = "crate::wire::exact")]
    pub cbs_amount: Decimal,
    /// Documentos que entraram na soma.
    #[serde(with = "crate::wire::exact")]
    pub documents: i64,
    /// Entre eles, os que não trazem os grupos da Reforma em item nenhum.
    #[serde(with = "crate::wire::exact")]
    pub documents_without_groups: i64,
    /// IBS total: parcela estadual mais a municipal.
    #[serde(with = "crate::wire::exact")]
    pub ibs_amount: Decimal,
    /// Soma da parcela municipal do IBS (`vIBSMun`).
    #[serde(with = "crate::wire::exact")]
    pub ibs_mun_amount: Decimal,
    /// Soma da parcela estadual do IBS (`vIBSUF`).
    #[serde(with = "crate::wire::exact")]
    pub ibs_uf_amount: Decimal,
    /// Soma do Imposto Seletivo (`vIS`).
    #[serde(with = "crate::wire::exact")]
    pub is_amount: Decimal,
}

/// Corpo de `POST /v1/fiscal/documents/{id}/reissue`.
///
/// Sem emitente, modelo, ambiente nem série: são os da nota rejeitada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReissueDocumentBody {
    /// Chave de idempotência, obrigatória como na emissão.
    /// Repetir devolve a nota já aceita.
    pub idempotency_key: String,
    /// Payload corrigido, no formato do `POST /v1/fiscal/documents`. Ausente
    /// repete o pedido gravado da rejeitada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub payload: Nullable<Map<String, Value>>,
}

impl ReissueDocumentBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
            payload: Nullable::Absent,
        }
    }

    /// Preenche `payload`.
    #[must_use]
    #[inline]
    pub fn payload(mut self, payload: impl Into<Nullable<Map<String, Value>>>) -> Self {
        self.payload = payload.into();
        self
    }
}

/// Aceite de risco registrado - **quem**, **quando**, **qual texto**.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RiskAcceptanceDto {
    /// Instante do aceite (RFC3339).
    pub accepted_at: DateTime<Utc>,
    /// Usuário que aceitou (id decimal como string).
    pub accepted_by: String,
    /// Versão do aviso de risco aceito.
    pub terms_version: String,
}

/// Resposta de `GET /v1/fiscal/sefaz-status`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SefazStatusDto {
    /// Ambiente consultado.
    pub environment: String,
    /// Uma linha por (UF, modelo) do rollout.
    pub rows: Vec<SefazStatusRowDto>,
}

/// Uma linha do painel de status da SEFAZ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SefazStatusRowDto {
    /// `verAplic` do autorizador.
    pub app_version: String,
    /// Quem atende essa UF/modelo (`SEFAZ-SP`, `SVRS`…). Explica por que
    /// estados diferentes caem no mesmo minuto.
    pub authorizer: String,
    /// `tMed`: tempo médio de resposta em segundos, informado pela SEFAZ.
    pub average_response_secs: i32,
    /// Justificativa gravada na abertura da janela.
    pub contingency_reason: String,
    /// Abertura da janela de contingência da UF (RFC3339; `null` = sem janela).
    pub contingency_since: Option<DateTime<Utc>>,
    /// `dhRetorno`: previsão de retorno (RFC3339), só em `cStat` 108/109;
    /// `null` nos demais.
    pub expected_return_at: Option<DateTime<Utc>>,
    /// Modelo do documento: `nfe` (55) ou `nfce` (65), o mesmo formato das
    /// notas. São webservices diferentes: um pode estar no ar
    /// com o outro fora.
    pub model: String,
    /// `xObs`: o aviso escrito pela própria SEFAZ.
    pub observation: String,
    /// Momento da observação (RFC3339; `null` = nunca observado).
    pub observed_at: Option<DateTime<Utc>>,
    /// De qual chamada veio a leitura (`status`, `authorization`, `query`…).
    pub source: String,
    /// `operational` | `impaired` | `unreachable` | `unknown`.
    ///
    /// `impaired` = a SEFAZ respondeu **dizendo** que está parada (`cStat`
    /// 108/109); `unreachable` = ninguém respondeu; `unknown` = nenhuma chamada
    /// passou por aqui ainda.
    pub state: FiscalAuthorizerState,
    /// Desde quando o estado atual dura (RFC3339; `null` = nunca observado).
    pub state_since: Option<DateTime<Utc>>,
    /// `cStat` observado (0 = sem leitura).
    pub status_code: i32,
    /// `xMotivo` correspondente.
    pub status_reason: String,
    /// UF atendida.
    pub uf: String,
}

/// Mensagem do Sefin (recusa ou alerta), ou da validação local (`LOCAL`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SefinMessageDto {
    /// Código da regra (`E0014`, `LOCAL`...).
    pub code: String,
    /// Complemento (vazio = ausente).
    pub complement: String,
    /// Descrição.
    pub description: String,
}

/// NFS-e (resposta). Campos vazios = ausente.
///
/// Ciclo: `pending` (aceita, número reservado) -> `signed` (DPS assinada,
/// enviada ao Sefin) -> `authorized` (tem `access_key`) ou `rejected` (ver
/// `messages`). Autorizada, pode ir a `cancelled` ou `substituted`. Estados
/// finais: `rejected`, `cancelled`, `substituted`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceInvoiceDto {
    /// Chave de acesso da NFS-e (50 dígitos), após a autorização.
    pub access_key: String,
    /// Autorização (RFC3339; `null` enquanto não autorizada).
    pub authorized_at: Option<DateTime<Utc>>,
    /// `true` = a nota não travou: o Sefin está fora, limitando (429) ou com
    /// erro (5xx, rede) e ela segue sozinha quando ele voltar, sem novo
    /// pedido. Só aparece em `pending`/`signed`; estado final é sempre `false`.
    pub awaiting_authorizer: bool,
    /// Desde quando a nota espera o autorizador (RFC3339; `null` se não está
    /// esperando).
    pub awaiting_authorizer_since: Option<DateTime<Utc>>,
    /// Por que o cancelamento direto está fechado (`null` = aberto, ou nota
    /// não autorizada). Fechado, só a análise fiscal do município cancela.
    pub cancel_blocked_reason: Option<FiscalServiceInvoiceCancelBlock>,
    /// Recusa do último pedido de cancelamento (vazio = nenhuma).
    pub cancel_messages: Vec<SefinMessageDto>,
    /// Fim do prazo do cancelamento direto (RFC3339): emissão + 730 dias, o
    /// máximo do Sistema Nacional; o município pode ter prazo menor, que o
    /// Sefin revela com `E0822`. `null` se a nota não está autorizada.
    pub cancellable_until: Option<DateTime<Utc>>,
    /// Cancelamento registrado no Sefin (RFC3339; `null` se não cancelada).
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Criação (RFC3339).
    pub created_at: DateTime<Utc>,
    /// Id da DPS (`DPS` + 42 dígitos).
    pub dps_id: String,
    /// Ambiente (`production` | `homologation`).
    pub environment: String,
    /// Snowflake da nota.
    pub id: String,
    /// Recusa ou alertas.
    pub messages: Vec<SefinMessageDto>,
    /// Número da DPS.
    #[serde(with = "crate::wire::exact")]
    pub number: i64,
    /// CNPJ do prestador.
    pub provider_cnpj: String,
    /// Série da DPS.
    pub series: i32,
    /// `pending` | `signed` | `authorized` | `rejected` | `cancelled` | `substituted`.
    pub status: FiscalServiceInvoiceStatus,
    /// Id da NFS-e que substituiu esta (`null` se nenhuma).
    pub substituted_by_id: Option<String>,
    /// Id da NFS-e que esta substitui (`null` se nenhuma).
    pub substitutes_id: Option<String>,
}

/// Lista paginada de NFS-e (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ServiceInvoicesListDto {
    /// Notas da página.
    pub items: Vec<ServiceInvoiceDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for ServiceInvoicesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for ServiceInvoicesListDto {
    type Item = ServiceInvoiceDto;
    fn into_items(self) -> Vec<ServiceInvoiceDto> {
        self.items
    }
}

/// Corpo de `PUT /v1/fiscal/dfe/sync` - liga/desliga o poll do AN para um CNPJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SetDfeSyncBody {
    /// CNPJ interessado - precisa ser um emitente cadastrado do tenant (é o A1
    /// dele que autentica a consulta no Ambiente Nacional).
    pub cnpj: String,
    /// Liga (`true`) ou desliga (`false`) o poll (sem perder a posição do cursor).
    pub enabled: bool,
    /// Ambiente: `production` | `homologation`.
    pub environment: String,
}

impl SetDfeSyncBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(cnpj: impl Into<String>, enabled: bool, environment: impl Into<String>) -> Self {
        Self {
            cnpj: cnpj.into(),
            enabled,
            environment: environment.into(),
        }
    }
}

/// Corpo de `POST /v1/fiscal/dfe/documents/{id}/return`: devolve ao
/// fornecedor parte ou toda a mercadoria de uma nota de compra recebida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupplierReturnBody {
    /// Texto somado à informação complementar da nota.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub additional_info: Nullable<String>,
    /// Ambiente: `production` | `homologation`.
    pub environment: String,
    /// Chave de idempotência, única por tenant. Repetir devolve a nota já
    /// aceita, sem gastar outro número. A tela gera uma por formulário.
    pub idempotency_key: String,
    /// Itens devolvidos (1-990, sem repetir o `item`).
    pub items: Vec<SupplierReturnItemBody>,
    /// Para que a compra foi feita, que decide o CFOP: `resale` |
    /// `industrialization` | `consumption` | `fixed_asset`.
    pub purchase_use: String,
    /// Série da NF-e.
    pub series: i32,
}

impl SupplierReturnBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        environment: impl Into<String>,
        idempotency_key: impl Into<String>,
        items: impl IntoIterator<Item = impl Into<SupplierReturnItemBody>>,
        purchase_use: impl Into<String>,
        series: i32,
    ) -> Self {
        Self {
            environment: environment.into(),
            idempotency_key: idempotency_key.into(),
            items: items.into_iter().map(Into::into).collect(),
            purchase_use: purchase_use.into(),
            series,
            additional_info: Nullable::Absent,
        }
    }

    /// Preenche `additional_info`.
    #[must_use]
    #[inline]
    pub fn additional_info(mut self, additional_info: impl Into<Nullable<String>>) -> Self {
        self.additional_info = additional_info.into();
        self
    }
}

/// Uma linha devolvida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SupplierReturnItemBody {
    /// `nItem` da nota de compra (o `number` de `GET.../items`).
    pub item: i32,
    /// Quantidade que volta, na unidade comercial da compra (decimal em
    /// texto, até 4 casas): maior que 0 e até a comprada.
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
}

impl SupplierReturnItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(item: i32, quantity: Decimal) -> Self {
        Self { item, quantity }
    }
}

/// Corpo de `POST /v1/fiscal/emitters/sync` - deriva o emitente da organização.
///
/// Só carrega o que **nenhum** cadastro fornece. CNPJ, razão social, IE e CRT
/// vêm da organização e do Plano Fiscal; mandá-los aqui seria reabrir a
/// divergência que a rota existe para fechar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[non_exhaustive]
pub struct SyncEmitterBody {
    /// CEP (exatamente 8 dígitos, sem máscara).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cep: Nullable<String>,
    /// Complemento (`xCpl`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// Bairro (`xBairro`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub district: Nullable<String>,
    /// Código IBGE do município (`cMun`, exatamente 7 dígitos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipality_code: Nullable<String>,
    /// Nome do município (`xMun`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipality_name: Nullable<String>,
    /// Número (`nro`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub number: Nullable<String>,
    /// Telefone (`fone`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub phone: Nullable<String>,
    /// Logradouro (`xLgr`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub street: Nullable<String>,
    /// UF do emitente (2 letras). Ausente = mantém a gravada; obrigatória na
    /// primeira sincronização.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub uf: Nullable<String>,
}

impl SyncEmitterBody {
    /// Sem nenhum campo preenchido.
    #[inline]
    pub fn new() -> Self {
        Self {
            cep: Nullable::Absent,
            complement: Nullable::Absent,
            district: Nullable::Absent,
            municipality_code: Nullable::Absent,
            municipality_name: Nullable::Absent,
            number: Nullable::Absent,
            phone: Nullable::Absent,
            street: Nullable::Absent,
            uf: Nullable::Absent,
        }
    }

    /// Preenche `cep`.
    #[must_use]
    #[inline]
    pub fn cep(mut self, cep: impl Into<Nullable<String>>) -> Self {
        self.cep = cep.into();
        self
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }

    /// Preenche `district`.
    #[must_use]
    #[inline]
    pub fn district(mut self, district: impl Into<Nullable<String>>) -> Self {
        self.district = district.into();
        self
    }

    /// Preenche `municipality_code`.
    #[must_use]
    #[inline]
    pub fn municipality_code(mut self, municipality_code: impl Into<Nullable<String>>) -> Self {
        self.municipality_code = municipality_code.into();
        self
    }

    /// Preenche `municipality_name`.
    #[must_use]
    #[inline]
    pub fn municipality_name(mut self, municipality_name: impl Into<Nullable<String>>) -> Self {
        self.municipality_name = municipality_name.into();
        self
    }

    /// Preenche `number`.
    #[must_use]
    #[inline]
    pub fn number(mut self, number: impl Into<Nullable<String>>) -> Self {
        self.number = number.into();
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<Nullable<String>>) -> Self {
        self.phone = phone.into();
        self
    }

    /// Preenche `street`.
    #[must_use]
    #[inline]
    pub fn street(mut self, street: impl Into<Nullable<String>>) -> Self {
        self.street = street.into();
        self
    }

    /// Preenche `uf`.
    #[must_use]
    #[inline]
    pub fn uf(mut self, uf: impl Into<Nullable<String>>) -> Self {
        self.uf = uf.into();
        self
    }
}

/// Resposta do cálculo - com selo Beta e proveniência.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxCalculationDto {
    /// `true` enquanto o motor estiver em Beta - o front DEVE exibir o aviso.
    pub beta: bool,
    /// Versão do motor que produziu o resultado.
    pub engine_version: String,
    /// `none` = **sem valor fiscal** (não substitui apuração/contador).
    pub fiscal_validity: String,
    /// Resultado por item.
    pub items: Vec<ItemTaxResultDto>,
    /// Versões de fonte usadas.
    pub provenance: Vec<ProvenanceEntryDto>,
    /// Id do snapshot imutável gravado (auditoria/reprodutibilidade).
    pub snapshot_id: String,
    /// Totais por tributo.
    pub totals: Vec<TributeTotalDto>,
}

/// Um campo em que o informado divergiu do calculado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxDivergenceDto {
    /// O que o motor calculou.
    #[serde(with = "crate::wire::exact")]
    pub calculated: Decimal,
    /// Campo do grupo (`cbs_amount`, `ibs_uf_rate`, `is_amount`…).
    pub field: String,
    /// O que o usuário informou - **foi este que saiu na nota**.
    #[serde(with = "crate::wire::exact")]
    pub informed: Decimal,
    /// Linha do item (1..n).
    pub line: i32,
}

/// Item da operação a calcular.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxItemBody {
    /// Acréscimos que compõem a base (frete/seguro). Ausente = `0`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub additions: Nullable<Decimal>,
    /// `cClassTrib` do **IBS/CBS** (NT 2025.002). Ausente = tributado integral.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cclasstrib: Nullable<String>,
    /// `cClassTribIS` - a classificação do **Imposto Seletivo**.
    ///
    /// ⚠️ É um código distinto do anterior: o leiaute separa `CST`/`cClassTrib`
    /// (IBS/CBS) de `CSTIS`/`cClassTribIS` (IS). Um só governando os dois faria
    /// uma isenção de Seletivo isentar também o IVA da mesma linha.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cclasstrib_is: Nullable<String>,
    /// CFOP - 4 dígitos.
    pub cfop: String,
    /// Descontos que reduzem a base. Ausente = `0`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub discount: Nullable<Decimal>,
    /// Número da linha (1..n) - casa o item com o resultado.
    pub line: i32,
    /// NCM - 8 dígitos.
    pub ncm: String,
    /// Quantidade comercial (decimal como string).
    #[serde(with = "crate::wire::exact")]
    pub quantity: Decimal,
    /// Valor unitário (decimal como string).
    #[serde(with = "crate::wire::exact")]
    pub unit_price: Decimal,
}

impl TaxItemBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        cfop: impl Into<String>,
        line: i32,
        ncm: impl Into<String>,
        quantity: Decimal,
        unit_price: Decimal,
    ) -> Self {
        Self {
            cfop: cfop.into(),
            line,
            ncm: ncm.into(),
            quantity,
            unit_price,
            additions: Nullable::Absent,
            cclasstrib: Nullable::Absent,
            cclasstrib_is: Nullable::Absent,
            discount: Nullable::Absent,
        }
    }

    /// Preenche `additions`.
    #[must_use]
    #[inline]
    pub fn additions(mut self, additions: impl Into<Nullable<Decimal>>) -> Self {
        self.additions = additions.into();
        self
    }

    /// Preenche `cclasstrib`.
    #[must_use]
    #[inline]
    pub fn cclasstrib(mut self, cclasstrib: impl Into<Nullable<String>>) -> Self {
        self.cclasstrib = cclasstrib.into();
        self
    }

    /// Preenche `cclasstrib_is`.
    #[must_use]
    #[inline]
    pub fn cclasstrib_is(mut self, cclasstrib_is: impl Into<Nullable<String>>) -> Self {
        self.cclasstrib_is = cclasstrib_is.into();
        self
    }

    /// Preenche `discount`.
    #[must_use]
    #[inline]
    pub fn discount(mut self, discount: impl Into<Nullable<Decimal>>) -> Self {
        self.discount = discount.into();
        self
    }
}

/// Configuração do Tax Engine para a sessão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxSettingsDto {
    /// Aceite da linha que decidiu.
    pub acceptance: Option<RiskAcceptanceDto>,
    /// O que **vale agora**, já resolvida a herança organização → tenant.
    pub beta_enabled: bool,
    /// Versão corrente do aviso de risco - é ESTA que o `PUT` precisa devolver.
    pub current_terms_version: String,
    /// De onde a resposta veio: `tenant`, `organization`, ou ausente quando
    /// nada foi configurado. Ausente ≠ desligado explicitamente - só o segundo
    /// tem aceite no histórico.
    pub effective_scope: Option<String>,
    /// A linha da organização ativa, se existir. Ausente = herdando do tenant.
    pub organization_row: Option<TaxSettingsRowDto>,
    /// A linha do tenant, se existir.
    pub tenant_row: Option<TaxSettingsRowDto>,
}

/// Uma linha de configuração, num escopo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaxSettingsRowDto {
    /// Aceite mais recente desta linha (sobrevive ao desligamento).
    pub acceptance: Option<RiskAcceptanceDto>,
    /// Motor ligado neste escopo.
    pub beta_enabled: bool,
    /// Vazio no escopo tenant.
    pub organization_id: Option<String>,
    /// `tenant` | `organization`.
    pub scope: String,
    /// Última alteração (RFC3339).
    pub updated_at: DateTime<Utc>,
}

/// Um tributo calculado num item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TributeOutcomeDto {
    /// Valor do tributo.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Base de cálculo aplicada (decimal como string).
    #[serde(with = "crate::wire::exact")]
    pub base: Decimal,
    /// Alíquota em **fração** (`"0.009"` = 0,9%).
    #[serde(with = "crate::wire::exact")]
    pub rate: Decimal,
    /// Tratamento aplicado (`tributado`, `isencao`, …).
    pub treatment: String,
    /// `cbs` | `ibs_uf` | `ibs_mun` | `is`.
    pub tribute: String,
}

/// Total de um tributo no documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TributeTotalDto {
    /// Soma nos itens.
    #[serde(with = "crate::wire::exact")]
    pub amount: Decimal,
    /// Qual tributo.
    pub tribute: String,
}

/// Corpo de `POST /v1/fiscal/certificates` - envia o A1 (PKCS#12) do emitente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UploadCertificateBody {
    /// CNPJ do emitente dono do certificado (apenas dígitos).
    pub emitter_cnpj: String,
    /// Senha do PKCS#12. Nunca persistida em claro.
    pub password: Secret,
    /// Arquivo PKCS#12 (`.pfx`/`.p12`) codificado em **base64 padrão**.
    pub pkcs12_base64: String,
}

impl UploadCertificateBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        emitter_cnpj: impl Into<String>,
        password: impl Into<Secret>,
        pkcs12_base64: impl Into<String>,
    ) -> Self {
        Self {
            emitter_cnpj: emitter_cnpj.into(),
            password: password.into(),
            pkcs12_base64: pkcs12_base64.into(),
        }
    }
}

/// Corpo de `PUT /v1/fiscal/csc` - cadastra/troca o CSC do emitente por ambiente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpsertCscBody {
    /// O segredo em si (16..=36 caracteres). Cifrado; jamais retorna.
    pub csc: String,
    /// idCSC fornecido pela SEFAZ da UF (1..=999999; vai no QR sem zeros à esquerda).
    pub csc_id: i32,
    /// CNPJ do emitente (apenas dígitos).
    pub emitter_cnpj: String,
    /// Ambiente: `production` | `homologation`.
    pub environment: String,
}

impl UpsertCscBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        csc: impl Into<String>,
        csc_id: i32,
        emitter_cnpj: impl Into<String>,
        environment: impl Into<String>,
    ) -> Self {
        Self {
            csc: csc.into(),
            csc_id,
            emitter_cnpj: emitter_cnpj.into(),
            environment: environment.into(),
        }
    }
}

/// Corpo de `POST /v1/fiscal/emitters` - cria ou atualiza um emitente por CNPJ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpsertEmitterBody {
    /// CEP (exatamente 8 dígitos, sem máscara).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cep: Nullable<String>,
    /// CNPJ do emitente (apenas dígitos, 14 posições).
    pub cnpj: String,
    /// Complemento (`xCpl`) - opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub complement: Nullable<String>,
    /// CRT - Código de Regime Tributário (1=Simples, 2=Simples excesso,
    /// 3=Normal, 4=Simples/MEI).
    pub crt: i32,
    /// Bairro (`xBairro`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub district: Nullable<String>,
    /// Inscrição Estadual (vazio = ausente / isento).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ie: Nullable<String>,
    /// Razão social (`xNome`).
    pub legal_name: String,
    /// Código IBGE do município (`cMun`, exatamente 7 dígitos).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipality_code: Nullable<String>,
    /// Nome do município (`xMun`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub municipality_name: Nullable<String>,
    /// Número (`nro`).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub number: Nullable<String>,
    /// Telefone (`fone`) - opcional.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub phone: Nullable<String>,
    /// Logradouro (`xLgr`) do endereço do emitente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub street: Nullable<String>,
    /// Nome fantasia (`xFant`; vazio = ausente).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub trade_name: Nullable<String>,
    /// UF do emitente (2 letras; roteia o autorizador).
    pub uf: String,
}

impl UpsertEmitterBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(
        cnpj: impl Into<String>,
        crt: i32,
        legal_name: impl Into<String>,
        uf: impl Into<String>,
    ) -> Self {
        Self {
            cnpj: cnpj.into(),
            crt,
            legal_name: legal_name.into(),
            uf: uf.into(),
            cep: Nullable::Absent,
            complement: Nullable::Absent,
            district: Nullable::Absent,
            ie: Nullable::Absent,
            municipality_code: Nullable::Absent,
            municipality_name: Nullable::Absent,
            number: Nullable::Absent,
            phone: Nullable::Absent,
            street: Nullable::Absent,
            trade_name: Nullable::Absent,
        }
    }

    /// Preenche `cep`.
    #[must_use]
    #[inline]
    pub fn cep(mut self, cep: impl Into<Nullable<String>>) -> Self {
        self.cep = cep.into();
        self
    }

    /// Preenche `complement`.
    #[must_use]
    #[inline]
    pub fn complement(mut self, complement: impl Into<Nullable<String>>) -> Self {
        self.complement = complement.into();
        self
    }

    /// Preenche `district`.
    #[must_use]
    #[inline]
    pub fn district(mut self, district: impl Into<Nullable<String>>) -> Self {
        self.district = district.into();
        self
    }

    /// Preenche `ie`.
    #[must_use]
    #[inline]
    pub fn ie(mut self, ie: impl Into<Nullable<String>>) -> Self {
        self.ie = ie.into();
        self
    }

    /// Preenche `municipality_code`.
    #[must_use]
    #[inline]
    pub fn municipality_code(mut self, municipality_code: impl Into<Nullable<String>>) -> Self {
        self.municipality_code = municipality_code.into();
        self
    }

    /// Preenche `municipality_name`.
    #[must_use]
    #[inline]
    pub fn municipality_name(mut self, municipality_name: impl Into<Nullable<String>>) -> Self {
        self.municipality_name = municipality_name.into();
        self
    }

    /// Preenche `number`.
    #[must_use]
    #[inline]
    pub fn number(mut self, number: impl Into<Nullable<String>>) -> Self {
        self.number = number.into();
        self
    }

    /// Preenche `phone`.
    #[must_use]
    #[inline]
    pub fn phone(mut self, phone: impl Into<Nullable<String>>) -> Self {
        self.phone = phone.into();
        self
    }

    /// Preenche `street`.
    #[must_use]
    #[inline]
    pub fn street(mut self, street: impl Into<Nullable<String>>) -> Self {
        self.street = street.into();
        self
    }

    /// Preenche `trade_name`.
    #[must_use]
    #[inline]
    pub fn trade_name(mut self, trade_name: impl Into<Nullable<String>>) -> Self {
        self.trade_name = trade_name.into();
        self
    }
}

/// Corpo de `POST /v1/fiscal/product-profiles` - cria (novo) ou versiona um perfil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UpsertProductProfileBody {
    /// `true` arquiva o perfil (sai das listagens e recusa emissão).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    /// `cBenef`: código de benefício fiscal da UF (8 ou 10 caracteres, ou
    /// `SEM CBENEF`). Ausente = sem código.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub benefit_code: Nullable<String>,
    /// `cClassTrib` do IBS e da CBS (6 dígitos): a classificação tributária da
    /// Reforma para o produto. Ausente = tributação integral na emissão calculada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cclasstrib: Nullable<String>,
    /// `cClassTribIS` (6 dígitos): classificação do Imposto Seletivo. Ausente =
    /// produto fora do Seletivo.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cclasstrib_is: Nullable<String>,
    /// CEST (7 dígitos). Obrigatório com ICMS-ST. Ausente = sem CEST.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub cest: Nullable<String>,
    /// CFOP (4 dígitos).
    pub cfop: String,
    /// `cProd` default.
    pub code: String,
    /// Grupo COFINS do perfil, como objeto (ou o texto JSON antigo).
    pub cofins_json: ProfileTaxGroup,
    /// `xProd` - descrição.
    pub description: String,
    /// `EXTIPI` (2 ou 3 dígitos). Ausente = sem exceção da TIPI.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub extipi: Nullable<String>,
    /// GTIN (ausente/vazio = SEM GTIN).
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub gtin: Nullable<String>,
    /// Grupo ICMS do perfil, como objeto (ex.:
    /// `{"type":"simples_nacional","origin":0,"csosn":102}`). O mesmo objeto
    /// como texto JSON continua aceito (forma antiga).
    pub icms_json: ProfileIcmsGroup,
    /// Grupo IPI em template: `{"type":"taxed","cst":"50","enq":"999","rate":"10.00"}`
    /// ou `{"type":"not_taxed","cst":"53","enq":"999"}`, como objeto (ou o
    /// texto JSON antigo). Ausente = sem IPI.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub ipi_json: Nullable<ProfileIpiGroup>,
    /// CNPJ do fabricante (`CNPJFab`), obrigatório com `scale = not_relevant`.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub manufacturer_cnpj: Nullable<String>,
    /// Nome de exibição.
    pub name: String,
    /// NCM (8 dígitos).
    pub ncm: String,
    /// Grupo PIS do perfil, como objeto (ou o texto JSON antigo).
    pub pis_json: ProfileTaxGroup,
    /// Vazio/ausente = perfil NOVO; preenchido = nova VERSÃO do perfil existente.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub profile_id: Nullable<String>,
    /// Escala de produção (`indEscala`, só com CEST): `relevant` ou
    /// `not_relevant`. Ausente = não informada.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub scale: Nullable<String>,
    /// Quantas unidades tributáveis cabem em uma comercial (decimal string,
    /// ex. `"12"`). Obrigatório com `taxable_unit`.
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub taxable_factor: Nullable<Decimal>,
    /// GTIN da unidade tributável (`cEANTrib`). Ausente = o mesmo da comercial.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub taxable_gtin: Nullable<String>,
    /// Unidade tributável (`uTrib`) quando difere da comercial, ex. `KG` para
    /// um produto vendido em caixa. Ausente = a mesma da comercial.
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub taxable_unit: Nullable<String>,
    /// Unidade comercial/tributável (`uCom`/`uTrib`).
    pub unit: String,
    /// Preço default (decimal string, ex. `"10.50"`; ausente = emissão exige preço).
    #[serde(
        default,
        skip_serializing_if = "Nullable::is_absent",
        with = "crate::wire::exact"
    )]
    pub unit_price: Nullable<Decimal>,
}

impl UpsertProductProfileBody {
    /// Com os campos obrigatórios.
    #[inline]
    pub fn new(required: UpsertProductProfileBodyRequired) -> Self {
        Self {
            cfop: required.cfop,
            code: required.code,
            cofins_json: required.cofins_json,
            description: required.description,
            icms_json: required.icms_json,
            name: required.name,
            ncm: required.ncm,
            pis_json: required.pis_json,
            unit: required.unit,
            archived: None,
            benefit_code: Nullable::Absent,
            cclasstrib: Nullable::Absent,
            cclasstrib_is: Nullable::Absent,
            cest: Nullable::Absent,
            extipi: Nullable::Absent,
            gtin: Nullable::Absent,
            ipi_json: Nullable::Absent,
            manufacturer_cnpj: Nullable::Absent,
            profile_id: Nullable::Absent,
            scale: Nullable::Absent,
            taxable_factor: Nullable::Absent,
            taxable_gtin: Nullable::Absent,
            taxable_unit: Nullable::Absent,
            unit_price: Nullable::Absent,
        }
    }

    /// Preenche `archived`.
    #[must_use]
    #[inline]
    pub fn archived(mut self, archived: bool) -> Self {
        self.archived = Some(archived);
        self
    }

    /// Preenche `benefit_code`.
    #[must_use]
    #[inline]
    pub fn benefit_code(mut self, benefit_code: impl Into<Nullable<String>>) -> Self {
        self.benefit_code = benefit_code.into();
        self
    }

    /// Preenche `cclasstrib`.
    #[must_use]
    #[inline]
    pub fn cclasstrib(mut self, cclasstrib: impl Into<Nullable<String>>) -> Self {
        self.cclasstrib = cclasstrib.into();
        self
    }

    /// Preenche `cclasstrib_is`.
    #[must_use]
    #[inline]
    pub fn cclasstrib_is(mut self, cclasstrib_is: impl Into<Nullable<String>>) -> Self {
        self.cclasstrib_is = cclasstrib_is.into();
        self
    }

    /// Preenche `cest`.
    #[must_use]
    #[inline]
    pub fn cest(mut self, cest: impl Into<Nullable<String>>) -> Self {
        self.cest = cest.into();
        self
    }

    /// Preenche `extipi`.
    #[must_use]
    #[inline]
    pub fn extipi(mut self, extipi: impl Into<Nullable<String>>) -> Self {
        self.extipi = extipi.into();
        self
    }

    /// Preenche `gtin`.
    #[must_use]
    #[inline]
    pub fn gtin(mut self, gtin: impl Into<Nullable<String>>) -> Self {
        self.gtin = gtin.into();
        self
    }

    /// Preenche `ipi_json`.
    #[must_use]
    #[inline]
    pub fn ipi_json(mut self, ipi_json: impl Into<Nullable<ProfileIpiGroup>>) -> Self {
        self.ipi_json = ipi_json.into();
        self
    }

    /// Preenche `manufacturer_cnpj`.
    #[must_use]
    #[inline]
    pub fn manufacturer_cnpj(mut self, manufacturer_cnpj: impl Into<Nullable<String>>) -> Self {
        self.manufacturer_cnpj = manufacturer_cnpj.into();
        self
    }

    /// Preenche `profile_id`.
    #[must_use]
    #[inline]
    pub fn profile_id(mut self, profile_id: impl Into<Nullable<String>>) -> Self {
        self.profile_id = profile_id.into();
        self
    }

    /// Preenche `scale`.
    #[must_use]
    #[inline]
    pub fn scale(mut self, scale: impl Into<Nullable<String>>) -> Self {
        self.scale = scale.into();
        self
    }

    /// Preenche `taxable_factor`.
    #[must_use]
    #[inline]
    pub fn taxable_factor(mut self, taxable_factor: impl Into<Nullable<Decimal>>) -> Self {
        self.taxable_factor = taxable_factor.into();
        self
    }

    /// Preenche `taxable_gtin`.
    #[must_use]
    #[inline]
    pub fn taxable_gtin(mut self, taxable_gtin: impl Into<Nullable<String>>) -> Self {
        self.taxable_gtin = taxable_gtin.into();
        self
    }

    /// Preenche `taxable_unit`.
    #[must_use]
    #[inline]
    pub fn taxable_unit(mut self, taxable_unit: impl Into<Nullable<String>>) -> Self {
        self.taxable_unit = taxable_unit.into();
        self
    }

    /// Preenche `unit_price`.
    #[must_use]
    #[inline]
    pub fn unit_price(mut self, unit_price: impl Into<Nullable<Decimal>>) -> Self {
        self.unit_price = unit_price.into();
        self
    }
}

/// Campos obrigatórios de [`UpsertProductProfileBody`].
#[derive(Debug, Clone, PartialEq)]
pub struct UpsertProductProfileBodyRequired {
    /// CFOP (4 dígitos).
    pub cfop: String,
    /// `cProd` default.
    pub code: String,
    /// Grupo COFINS do perfil, como objeto (ou o texto JSON antigo).
    pub cofins_json: ProfileTaxGroup,
    /// `xProd` - descrição.
    pub description: String,
    /// Grupo ICMS do perfil, como objeto (ex.:
    /// `{"type":"simples_nacional","origin":0,"csosn":102}`). O mesmo objeto
    /// como texto JSON continua aceito (forma antiga).
    pub icms_json: ProfileIcmsGroup,
    /// Nome de exibição.
    pub name: String,
    /// NCM (8 dígitos).
    pub ncm: String,
    /// Grupo PIS do perfil, como objeto (ou o texto JSON antigo).
    pub pis_json: ProfileTaxGroup,
    /// Unidade comercial/tributável (`uCom`/`uTrib`).
    pub unit: String,
}

/// Pedido de pacote de XMLs (resposta). Campos vazios = ausente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct XmlPackageDto {
    /// Pedido (RFC3339).
    pub created_at: DateTime<Utc>,
    /// XMLs de nota no zip (eventos não contam). Zero com `ready`: o mês não
    /// teve nota, e não há link.
    pub documents: i32,
    /// `too_many_documents` | `too_large` | `unavailable`. Vazio sem falha.
    pub failure: String,
    /// Fim da montagem (RFC3339; `null` enquanto em aberto).
    pub finished_at: Option<DateTime<Utc>>,
    /// Snowflake do pedido.
    pub id: String,
    /// Mês (`AAAA-MM`).
    pub month: String,
    /// Tamanho do zip em bytes.
    #[serde(with = "crate::wire::exact")]
    pub size_bytes: i64,
    /// `pending` | `building` | `ready` | `failed` | `dead`.
    pub status: FiscalXmlPackageStatus,
    /// Link do zip, com prazo. Vazio até ficar pronto.
    pub url: String,
    /// Até quando o link vale (RFC3339; `null` até ficar pronto).
    pub url_expires_at: Option<DateTime<Utc>>,
}

/// Lista paginada de pedidos (envelope keyset).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct XmlPackagesListDto {
    /// Pedidos da página.
    pub items: Vec<XmlPackageDto>,
    /// Cursor opaco da próxima página (vazio = última página).
    pub next_page_token: String,
}

impl crate::Page for XmlPackagesListDto {
    fn next_page_token(&self) -> Option<&str> {
        Some(&self.next_page_token)
    }
}

impl crate::ItemPage for XmlPackagesListDto {
    type Item = XmlPackageDto;
    fn into_items(self) -> Vec<XmlPackageDto> {
        self.items
    }
}
