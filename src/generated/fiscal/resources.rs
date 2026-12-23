//! Rotas do módulo `fiscal`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    CancelDocumentBody, CancelServiceInvoiceBody, CertificateDto, CertificateLinkDto,
    CorrectDocumentBody, CreateXmlPackageBody, CscInfoDto, CscStatusDto, DfeDocumentWithXmlDto,
    DfeDownloadDto, DfeItemsDto, DfeSyncStateDto, DocumentEventsListDto, DocumentPayloadDto,
    DocumentTaxSnapshotDto, EmitterDto, FiscalDocumentDto, IbptTableImportedDto, IcmsUfRateDto,
    ImportIbptTableBody, InutilizeRangeBody, IssueDocumentBody, IssueServiceInvoiceBody,
    LinkCertificateBody, ManifestDfeBody, PreviewTaxesBody, ProductProfileDto, PutIcmsUfRateBody,
    PutTaxSettingsBody, ReconcileDocumentDto, ReissueDocumentBody, SefazStatusDto,
    ServiceInvoiceDto, SetDfeSyncBody, SupplierReturnBody, SyncEmitterBody, TaxCalculationDto,
    TaxSettingsDto, UploadCertificateBody, UpsertCscBody, UpsertEmitterBody,
    UpsertProductProfileBody, XmlPackageDto,
};
use crate::{Call, Ferrazio, RawResponse};
use reqwest::Method;

/// Rotas de `fiscal`. Acesso: `fz.fiscal()`.
#[derive(Debug, Clone)]
pub struct Fiscal(pub(crate) Ferrazio);

impl Fiscal {
    /// Rotas de `fiscal.aliquotas_por_uf`.
    pub fn aliquotas_por_uf(&self) -> AliquotasPorUf {
        AliquotasPorUf(self.0.clone())
    }

    /// Rotas de `fiscal.autorizador`.
    pub fn autorizador(&self) -> Autorizador {
        Autorizador(self.0.clone())
    }

    /// Rotas de `fiscal.certificados`.
    pub fn certificados(&self) -> Certificados {
        Certificados(self.0.clone())
    }

    /// Rotas de `fiscal.csc`.
    pub fn csc(&self) -> Csc {
        Csc(self.0.clone())
    }

    /// Rotas de `fiscal.distribuicao_df_e`.
    pub fn distribuicao_df_e(&self) -> DistribuicaoDfE {
        DistribuicaoDfE(self.0.clone())
    }

    /// Rotas de `fiscal.documentos`.
    pub fn documentos(&self) -> Documentos {
        Documentos(self.0.clone())
    }

    /// Rotas de `fiscal.emitentes`.
    pub fn emitentes(&self) -> Emitentes {
        Emitentes(self.0.clone())
    }

    /// Rotas de `fiscal.inutilizacao`.
    pub fn inutilizacao(&self) -> Inutilizacao {
        Inutilizacao(self.0.clone())
    }

    /// Rotas de `fiscal.nfs_e`.
    pub fn nfs_e(&self) -> NfsE {
        NfsE(self.0.clone())
    }

    /// Rotas de `fiscal.perfis_de_produto`.
    pub fn perfis_de_produto(&self) -> PerfisDeProduto {
        PerfisDeProduto(self.0.clone())
    }

    /// Rotas de `fiscal.reforma_tributaria`.
    pub fn reforma_tributaria(&self) -> ReformaTributaria {
        ReformaTributaria(self.0.clone())
    }

    /// Rotas de `fiscal.tabela_do_ibpt`.
    pub fn tabela_do_ibpt(&self) -> TabelaDoIbpt {
        TabelaDoIbpt(self.0.clone())
    }

    /// Rotas de `fiscal.tax`.
    pub fn tax(&self) -> Tax {
        Tax(self.0.clone())
    }
}

/// Rotas de `fiscal.aliquotas_por_uf`. Acesso: `fz.fiscal().aliquotas_por_uf()`.
#[derive(Debug, Clone)]
pub struct AliquotasPorUf(pub(crate) Ferrazio);

impl AliquotasPorUf {
    /// Apaga a linha de uma UF numa data de início.
    ///
    /// Se havia uma vigência anterior, ela volta a valer a partir desta data.
    ///
    /// - `uf`: Sigla da UF
    /// - `valid_from`: Início da vigência, YYYY-MM-DD
    ///
    /// Rota: `DELETE /v1/fiscal/icms-uf-rates/{uf}/{valid_from}`
    #[inline]
    pub fn delete_one(&self, uf: &str, valid_from: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/fiscal/icms-uf-rates/{uf}/{valid_from}",
            &[&uf, &valid_from],
        )
    }

    /// Lista a tabela de alíquota interna e FCP por UF do tenant.
    ///
    /// Traz todas as vigências, da linha mais nova para a mais antiga. A emissão
    /// usa, para cada UF, a linha de maior `valid_from` até a data da nota.
    ///
    /// Rota: `GET /v1/fiscal/icms-uf-rates`
    #[inline]
    pub fn list(&self) -> ops::AliquotasPorUfList {
        ops::AliquotasPorUfList(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/icms-uf-rates",
            &[],
        ))
    }

    /// Grava a alíquota interna e o FCP de uma UF a partir de uma data.
    ///
    /// A mesma UF e data trocam a linha anterior; uma data nova abre uma vigência
    /// nova, e as notas antigas continuam explicáveis pela linha que valia nelas.
    ///
    /// Rota: `PUT /v1/fiscal/icms-uf-rates`
    #[inline]
    pub fn put_one(&self, body: &PutIcmsUfRateBody) -> Call<IcmsUfRateDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/fiscal/icms-uf-rates", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.autorizador`. Acesso: `fz.fiscal().autorizador()`.
#[derive(Debug, Clone)]
pub struct Autorizador(pub(crate) Ferrazio);

impl Autorizador {
    /// Consulta a saúde do autorizador SEFAZ de uma UF/ambiente.
    ///
    /// Consulta a saúde do autorizador da SEFAZ para uma UF e ambiente.
    ///
    /// É a pergunta que precede a decisão de contingência: quando o autorizador está
    /// fora, a emissão não é erro do sistema, e o caminho é o modo de contingência
    /// previsto para aquela UF.
    ///
    /// Rota: `GET /v1/fiscal/authorizer-status`
    #[inline]
    pub fn check(&self, uf: &str, environment: &str) -> ops::AutorizadorCheck {
        let mut call = Call::json(&self.0, Method::GET, "/v1/fiscal/authorizer-status", &[]);
        call.set_query("uf", &uf);
        call.set_query("environment", &environment);
        ops::AutorizadorCheck(call)
    }

    /// Painel de status da SEFAZ: rollout inteiro, última leitura observada.
    ///
    /// Responde "o problema é da SEFAZ ou é meu?" sem consumir chamada externa: as
    /// leituras são subproduto do tráfego real (autorização, consulta, evento,
    /// inutilização). Sondar a SEFAZ a cada carregamento levaria ao `cStat 656`
    /// (consumo indevido), cujo bloqueio é por CNPJ e dura uma hora.
    ///
    /// Rota: `GET /v1/fiscal/sefaz-status`
    #[inline]
    pub fn panel(&self, environment: &str) -> Call<SefazStatusDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/fiscal/sefaz-status", &[]);
        call.set_query("environment", &environment);
        call
    }
}

/// Rotas de `fiscal.certificados`. Acesso: `fz.fiscal().certificados()`.
#[derive(Debug, Clone)]
pub struct Certificados(pub(crate) Ferrazio);

impl Certificados {
    /// Confere a ligação no Cofre agora, sem esperar o vigia.
    ///
    /// É o "Conferir agora" depois de o admin do cofre autorizar: devolve a
    /// ligação como ficou. Se o Cofre não responde, nada muda e o vigia confere de
    /// novo sozinho.
    ///
    /// - `id`: Snowflake da ligação
    ///
    /// Rota: `POST /v1/fiscal/certificate-links/{id}/check`
    #[inline]
    pub fn check_link(&self, id: &str) -> Call<CertificateLinkDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/certificate-links/{id}/check",
            &[&id],
        )
    }

    /// Liga o emitente a um certificado A1 do Cofre.
    ///
    /// O Fiscal abre o arquivo no Cofre como executor próprio, confere a senha e
    /// o CNPJ do titular e guarda a cópia que assina, cifrada como a do upload.
    /// Sem autorização do admin do cofre, a ligação nasce `pending` e o pedido
    /// aparece na aba Ferramentas do cofre. Ligar de novo troca a ligação
    /// anterior do emitente.
    ///
    /// Rota: `POST /v1/fiscal/certificate-links`
    #[inline]
    pub fn link(&self, body: &LinkCertificateBody) -> Call<CertificateLinkDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/certificate-links", &[]);
        call.set_json(body);
        call
    }

    /// Lista os certificados do tenant (só metadados) com paginação por cursor.
    ///
    /// Lista os certificados do tenant, **somente metadados**: titular, validade e
    /// emitente vinculado.
    ///
    /// O certificado é armazenado cifrado e nunca sai por esta API. Devolver o arquivo
    /// ou a senha entregaria a capacidade de assinar em nome do cliente.
    ///
    /// Rota: `GET /v1/fiscal/certificates`
    #[inline]
    pub fn list(&self) -> ops::CertificadosList {
        ops::CertificadosList(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/certificates",
            &[],
        ))
    }

    /// Lista as ligações de certificado do Cofre do tenant, da mais nova.
    ///
    /// Cada item traz a situação da ligação (`pending` até o admin do cofre
    /// autorizar, `active` quando a cópia assina, `failed` quando o arquivo não
    /// serve ou sumiu) e o arquivo do Cofre de onde veio a cópia. Paginação por
    /// cursor.
    ///
    /// Rota: `GET /v1/fiscal/certificate-links`
    #[inline]
    pub fn list_links(&self) -> ops::CertificadosListLinks {
        ops::CertificadosListLinks(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/certificate-links",
            &[],
        ))
    }

    /// Desfaz a ligação com o certificado do Cofre.
    ///
    /// A cópia que o Fiscal guardava deixa de assinar na hora; o arquivo no Cofre
    /// não muda.
    ///
    /// - `id`: Snowflake da ligação
    ///
    /// Rota: `DELETE /v1/fiscal/certificate-links/{id}`
    #[inline]
    pub fn unlink(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/fiscal/certificate-links/{id}",
            &[&id],
        )
    }

    /// Carrega o certificado A1 (PKCS#12) de um emitente.
    ///
    /// O `.pfx` chega em base64; a API cifra a chave privada e
    /// descarta a senha. Retorna só metadados (validade, titular, fingerprint).
    ///
    /// Rota: `POST /v1/fiscal/certificates`
    #[inline]
    pub fn upload(&self, body: &UploadCertificateBody) -> Call<CertificateDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/certificates", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.csc`. Acesso: `fz.fiscal().csc()`.
#[derive(Debug, Clone)]
pub struct Csc(pub(crate) Ferrazio);

impl Csc {
    /// Diz se o (emitente, ambiente) já tem CSC cadastrado.
    ///
    /// O segredo **nunca** volta em leitura - por isso a UI precisa desta consulta
    /// para distinguir "não cadastrado" de "cadastrado".
    ///
    /// Rota: `GET /v1/fiscal/csc`
    #[inline]
    pub fn status(&self, emitter_cnpj: &str, environment: &str) -> Call<CscStatusDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/fiscal/csc", &[]);
        call.set_query("emitter_cnpj", &emitter_cnpj);
        call.set_query("environment", &environment);
        call
    }

    /// Cadastra ou troca o CSC de um emitente para um ambiente.
    ///
    /// Cadastra ou troca o Código de Segurança do Contribuinte de um emitente para um
    /// ambiente.
    ///
    /// O CSC é o segredo que assina o QR Code da NFC-e: sem ele o cupom não é emitido.
    /// Homologação e produção têm códigos distintos, e trocá-los invalida os cupons do
    /// ambiente correspondente.
    ///
    /// Rota: `PUT /v1/fiscal/csc`
    #[inline]
    pub fn upsert(&self, body: &UpsertCscBody) -> Call<CscInfoDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/fiscal/csc", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.distribuicao_df_e`. Acesso: `fz.fiscal().distribuicao_df_e()`.
#[derive(Debug, Clone)]
pub struct DistribuicaoDfE(pub(crate) Ferrazio);

impl DistribuicaoDfE {
    /// Baixa o documento completo de um resumo, por chave de acesso (`consChNFe`).
    ///
    /// O resumo que o Ambiente Nacional entrega na distribuição não carrega os itens
    /// da nota por layout: sem este caminho, a listagem de itens de uma nota que
    /// chegou como resumo fica vazia para sempre e não há o que conferir na entrada
    /// de estoque.
    ///
    /// A SEFAZ só libera o XML completo ao destinatário depois da manifestação, que
    /// é ato do contribuinte e nunca automática: chamar antes disso é recusado aqui
    /// mesmo, com a razão explícita, em vez de gastar uma ida ao Ambiente Nacional
    /// para voltar um código que a tela teria de traduzir.
    ///
    /// Repetir a chamada é barato e não duplica nada.
    ///
    /// - `id`: Resumo recebido a completar
    ///
    /// Rota: `POST /v1/fiscal/dfe/documents/{id}/download`
    #[inline]
    pub fn download(&self, id: &str) -> Call<DfeDownloadDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/dfe/documents/{id}/download",
            &[&id],
        )
    }

    /// Itens (`<det>`) do documento recebido - insumo da conferência de recebimento.
    ///
    /// Devolve os itens do documento recebido.
    ///
    /// É o insumo da conferência de recebimento no estoque: cada item traz o que o
    /// fornecedor declarou ter enviado, que é contra o que a doca confere.
    ///
    /// - `id`: Documento recebido
    ///
    /// Rota: `GET /v1/fiscal/dfe/documents/{id}/items`
    #[inline]
    pub fn get_items(&self, id: &str) -> Call<DfeItemsDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/dfe/documents/{id}/items",
            &[&id],
        )
    }

    /// Retorna um documento recebido + o XML byte-a-byte (base64).
    ///
    /// Devolve o documento recebido e o XML **byte a byte**, em base64.
    ///
    /// O XML original é o documento legal, não a interpretação dele: guardar e devolver
    /// exatamente os bytes recebidos é o que permite revalidar a assinatura depois.
    ///
    /// - `id`: Documento recebido
    ///
    /// Rota: `GET /v1/fiscal/dfe/documents/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<DfeDocumentWithXmlDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/dfe/documents/{id}",
            &[&id],
        )
    }

    /// Lê o estado da busca automática de um interessado, sem alterar nada.
    ///
    /// Diz se a busca automática de documentos recebidos está ligada para o CNPJ no
    /// ambiente, até que NSU já foi lido e quando foi a última consulta ao Ambiente
    /// Nacional.
    ///
    /// Busca que nunca foi ligada volta desligada, com NSU zero e `last_polled_at`
    /// nulo: não é erro.
    ///
    /// Rota: `GET /v1/fiscal/dfe/sync`
    #[inline]
    pub fn get_sync(&self, cnpj: &str, environment: &str) -> Call<DfeSyncStateDto> {
        let mut call = Call::json(&self.0, Method::GET, "/v1/fiscal/dfe/sync", &[]);
        call.set_query("cnpj", &cnpj);
        call.set_query("environment", &environment);
        call
    }

    /// Lista os documentos recebidos do AN com paginação por cursor (mais recente primeiro).
    ///
    /// Lista os documentos recebidos de terceiros, do mais recente para o mais antigo,
    /// paginados por cursor opaco.
    ///
    /// São notas que outros emitiram contra o CNPJ do emitente: entrada de mercadoria,
    /// serviço tomado, devolução.
    ///
    /// Rota: `GET /v1/fiscal/dfe/documents`
    #[inline]
    pub fn list(&self) -> ops::DistribuicaoDfEList {
        ops::DistribuicaoDfEList(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/dfe/documents",
            &[],
        ))
    }

    /// Manifesta o destinatário (evento 2102xx registrado no Ambiente Nacional).
    ///
    /// Registra a manifestação do destinatário no Ambiente Nacional: ciência,
    /// confirmação, desconhecimento ou operação não realizada.
    ///
    /// Manifestar é ato com efeito legal e prazo, não organização interna: é o que
    /// declara à SEFAZ o que o destinatário reconhece daquela operação.
    ///
    /// - `id`: Documento recebido
    ///
    /// Rota: `POST /v1/fiscal/dfe/documents/{id}/manifest`
    #[inline]
    pub fn manifest(&self, id: &str, body: &ManifestDfeBody) -> ops::DistribuicaoDfEManifest {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/dfe/documents/{id}/manifest",
            &[&id],
        );
        call.set_json(body);
        ops::DistribuicaoDfEManifest(call)
    }

    /// Liga/desliga o poll do NFeDistribuicaoDFe (AN) para um emitente do tenant.
    ///
    /// Liga ou desliga a busca automática de documentos emitidos **contra** o emitente
    /// no Ambiente Nacional.
    ///
    /// A busca é por cursor de NSU: cada consulta continua de onde a anterior parou, e
    /// é isso que impede tanto o buraco quanto a releitura infinita do histórico.
    ///
    /// Rota: `PUT /v1/fiscal/dfe/sync`
    #[inline]
    pub fn set_sync(&self, body: &SetDfeSyncBody) -> Call<DfeSyncStateDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/fiscal/dfe/sync", &[]);
        call.set_json(body);
        call
    }

    /// Emite a devolução ao fornecedor de uma nota de compra recebida.
    ///
    /// O serviço fiscal lê a nota de compra guardada e monta a devolução: o
    /// fornecedor vira o destinatário, cada item sai como ele o declarou, e o
    /// ICMS, a ST e o IPI da compra são repetidos na proporção do que volta (o
    /// IPI no grupo próprio da devolução). Quem pede escolhe só os itens, as
    /// quantidades e para que a compra foi feita, que decide o CFOP.
    ///
    /// Aceita e devolve na hora, como a emissão comum: a conversa com a SEFAZ vem
    /// depois; acompanhe pelo `GET /v1/fiscal/documents/{id}`.
    ///
    /// - `id`: Nota de compra recebida
    ///
    /// Rota: `POST /v1/fiscal/dfe/documents/{id}/return`
    #[inline]
    pub fn supplier_return(&self, id: &str, body: &SupplierReturnBody) -> Call<FiscalDocumentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/dfe/documents/{id}/return",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.documentos`. Acesso: `fz.fiscal().documentos()`.
#[derive(Debug, Clone)]
pub struct Documentos(pub(crate) Ferrazio);

impl Documentos {
    /// Cancela um documento autorizado (evento 110111, dentro do prazo da UF).
    ///
    /// Cancela um documento **autorizado**, registrando o evento correspondente na
    /// SEFAZ.
    ///
    /// Só vale dentro do prazo da UF e antes da circulação da mercadoria. Fora disso o
    /// caminho não é cancelar, é emitir nota de devolução: o cancelamento é recusado
    /// pela própria SEFAZ, não por nós.
    ///
    /// - `id`: Documento autorizado
    ///
    /// Rota: `POST /v1/fiscal/documents/{id}/cancel`
    #[inline]
    pub fn cancel(&self, id: &str, body: &CancelDocumentBody) -> ops::DocumentosCancel {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/documents/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        ops::DocumentosCancel(call)
    }

    /// Registra uma Carta de Correção (CC-e 110110) - não altera valores nem estado.
    ///
    /// Registra uma Carta de Correção. Ela corrige erro que **não** muda valores,
    /// impostos, partes nem data da operação.
    ///
    /// É o instrumento certo para descrição e dados acessórios; para o resto, o caminho
    /// é cancelamento ou nota de devolução.
    ///
    /// - `id`: Documento autorizado
    ///
    /// Rota: `POST /v1/fiscal/documents/{id}/correction`
    #[inline]
    pub fn correct(&self, id: &str, body: &CorrectDocumentBody) -> ops::DocumentosCorrect {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/documents/{id}/correction",
            &[&id],
        );
        call.set_json(body);
        ops::DocumentosCorrect(call)
    }

    /// Pede o pacote de XMLs de um mês.
    ///
    /// Junta num zip as NF-e e NFC-e autorizadas ou canceladas do mês, com os
    /// eventos, e as NFS-e autorizadas. A montagem roda fora da requisição: o
    /// pedido volta na hora e o link aparece quando ficar pronto. Pedir de novo o
    /// mesmo mês enquanto monta devolve o mesmo pedido.
    ///
    /// Rota: `POST /v1/fiscal/xml-packages`
    #[inline]
    pub fn create(&self, body: &CreateXmlPackageBody) -> Call<XmlPackageDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/xml-packages", &[]);
        call.set_json(body);
        call
    }

    /// Retorna um documento fiscal pelo id.
    ///
    /// Devolve o documento fiscal pelo id, com o estado atual do ciclo de vida:
    /// rascunho, autorizado, rejeitado, cancelado ou em contingência.
    ///
    /// - `id`: Documento
    ///
    /// Rota: `GET /v1/fiscal/documents/{id}`
    #[inline]
    pub fn get_document(&self, id: &str) -> Call<FiscalDocumentDto> {
        Call::json(&self.0, Method::GET, "/v1/fiscal/documents/{id}", &[&id])
    }

    /// O pedido de emissão de uma nota, como chegou.
    ///
    /// É o que a tela usa para abrir "corrigir e emitir de novo" já preenchido:
    /// itens por perfil continuam citando o perfil, e não o item expandido que
    /// vai no XML.
    ///
    /// - `id`: Documento
    ///
    /// Rota: `GET /v1/fiscal/documents/{id}/payload`
    #[inline]
    pub fn get_payload(&self, id: &str) -> Call<DocumentPayloadDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/documents/{id}/payload",
            &[&id],
        )
    }

    /// Baixa o XML de um documento fiscal.
    ///
    /// Devolve o XML byte a byte, para quem precisa anexar a nota fora da
    /// plataforma (o pedido do marketplace, o contador). Documento ainda sem XML
    /// responde 404 igual a documento inexistente: a existência não vaza.
    ///
    /// - `id`: Documento
    ///
    /// Rota: `GET /v1/fiscal/documents/{id}/xml`
    #[inline]
    pub fn get_xml(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/fiscal/documents/{id}/xml",
            &[&id],
        )
    }

    /// Retorna um pedido de pacote de XMLs.
    ///
    /// Com `ready`, traz o link do zip e até quando ele vale.
    ///
    /// - `id`: Pedido
    ///
    /// Rota: `GET /v1/fiscal/xml-packages/{id}`
    #[inline]
    pub fn get_xml_package(&self, id: &str) -> Call<XmlPackageDto> {
        Call::json(&self.0, Method::GET, "/v1/fiscal/xml-packages/{id}", &[&id])
    }

    /// Emite um documento fiscal (aceita e enfileira; acompanhe por `GET`).
    ///
    /// Aceita a emissão e devolve na hora, com o documento em rascunho e a numeração já
    /// alocada. A conversa com a SEFAZ acontece depois, fora do caminho da requisição.
    ///
    /// A separação existe porque assinar, validar contra o esquema e falar SOAP com a
    /// SEFAZ é lento e falha de formas que não cabem numa resposta HTTP. O que a
    /// emissão garante em transação é o que não pode ser refeito: número reservado e
    /// tarefa registrada. Acompanhe o desfecho pelo `GET` do documento.
    ///
    /// Rota: `POST /v1/fiscal/documents`
    #[inline]
    pub fn issue(&self, body: &IssueDocumentBody) -> Call<FiscalDocumentDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/documents", &[]);
        call.set_json(body);
        call
    }

    /// Lista os documentos do tenant com paginação por cursor e filtros opcionais.
    ///
    /// Lista os documentos do tenant com paginação por cursor opaco e filtros
    /// opcionais.
    ///
    /// Rota: `GET /v1/fiscal/documents`
    #[inline]
    pub fn list_documents(&self) -> ops::DocumentosListDocuments {
        ops::DocumentosListDocuments(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/documents",
            &[],
        ))
    }

    /// Lista os eventos (cancelamento/CC-e) de um documento.
    ///
    /// Lista os eventos do documento, como cancelamento e cartas de correção, na ordem
    /// em que foram registrados.
    ///
    /// O documento sozinho não conta a história inteira: é a sequência de eventos que
    /// diz o que aconteceu com ele depois de autorizado.
    ///
    /// - `id`: Documento
    ///
    /// Rota: `GET /v1/fiscal/documents/{id}/events`
    #[inline]
    pub fn list_events(&self, id: &str) -> Call<DocumentEventsListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/documents/{id}/events",
            &[&id],
        )
    }

    /// Lista os pedidos de pacote de XMLs do tenant.
    ///
    /// Mais recentes primeiro, com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/fiscal/xml-packages`
    #[inline]
    pub fn list_xml_packages(&self) -> ops::DocumentosListXmlPackages {
        ops::DocumentosListXmlPackages(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/xml-packages",
            &[],
        ))
    }

    /// Pergunta à SEFAZ a situação REAL do documento e acerta o estado local.
    ///
    /// Use quando o desfecho da emissão se perdeu - timeout, worker derrubado no
    /// meio, resposta que chegou tarde - e o documento ficou preso em
    /// `transmitting`. A consulta (`NfeConsultaProtocolo4`) é a **única** forma de
    /// saber se a nota foi autorizada; sem ela, retransmitir arrisca duplicar
    /// documento fiscal e desistir arrisca abandonar uma nota já válida.
    ///
    /// A resposta `not_found_at_sefaz` (`cStat 217`) é a mais útil: prova que a nota
    /// nunca chegou, e portanto que reemitir é seguro.
    ///
    /// ⚠️ **Não use em laço.** A SEFAZ responde consumo indevido (`cStat 656`) a
    /// quem repete a mesma chave em excesso, e o bloqueio é por CNPJ - atinge a
    /// emissão inteira, não só a consulta.
    ///
    /// - `id`: Documento com desfecho perdido
    ///
    /// Rota: `POST /v1/fiscal/documents/{id}/reconcile`
    #[inline]
    pub fn reconcile(&self, id: &str) -> Call<ReconcileDocumentDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/documents/{id}/reconcile",
            &[&id],
        )
    }

    /// Emite de novo uma nota rejeitada, corrigida ou não.
    ///
    /// Rejeição não usa o número na SEFAZ, então a nota nova sai com o mesmo
    /// número e a rejeitada não vira lacuna a inutilizar. Exceções: quando a SEFAZ
    /// disse que o número já está usado (`539`) ou quando ele foi inutilizado, a
    /// nota sai com o próximo. Emitente, modelo, ambiente e série são os da
    /// rejeitada. Sem `payload`, repete o pedido gravado.
    ///
    /// - `id`: Documento rejeitado
    ///
    /// Rota: `POST /v1/fiscal/documents/{id}/reissue`
    #[inline]
    pub fn reissue(&self, id: &str, body: &ReissueDocumentBody) -> Call<FiscalDocumentDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/documents/{id}/reissue",
            &[&id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.emitentes`. Acesso: `fz.fiscal().emitentes()`.
#[derive(Debug, Clone)]
pub struct Emitentes(pub(crate) Ferrazio);

impl Emitentes {
    /// Lista os emitentes do tenant com paginação por cursor.
    ///
    /// Lista os emitentes do tenant com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/fiscal/emitters`
    #[inline]
    pub fn list(&self) -> ops::EmitentesList {
        ops::EmitentesList(Call::json(&self.0, Method::GET, "/v1/fiscal/emitters", &[]))
    }

    /// Deriva o emitente da organização ativa: CNPJ do cadastro + IE/CRT do Plano
    /// Fiscal. Cria na primeira chamada e atualiza depois.
    ///
    /// Deriva o emitente a partir da organização ativa: o CNPJ vem do cadastro, e a
    /// inscrição estadual e o regime vêm do plano fiscal.
    ///
    /// Evita redigitar dado que o sistema já tem e que, digitado duas vezes, diverge.
    /// Cria na primeira chamada e atualiza nas seguintes.
    ///
    /// Rota: `POST /v1/fiscal/emitters/sync`
    #[inline]
    pub fn sync_from_organization(&self, body: &SyncEmitterBody) -> Call<EmitterDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/emitters/sync", &[]);
        call.set_json(body);
        call
    }

    /// Cria ou atualiza um emitente fiscal (upsert por CNPJ).
    ///
    /// Cria ou atualiza o emitente, usando o CNPJ como chave: enviar duas vezes
    /// atualiza em vez de duplicar.
    ///
    /// Emitente é quem assina a nota, com CNPJ, inscrição estadual, UF e regime
    /// tributário. Sem ele, e sem certificado, não há emissão.
    ///
    /// Rota: `POST /v1/fiscal/emitters`
    #[inline]
    pub fn upsert(&self, body: &UpsertEmitterBody) -> Call<EmitterDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/emitters", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.inutilizacao`. Acesso: `fz.fiscal().inutilizacao()`.
#[derive(Debug, Clone)]
pub struct Inutilizacao(pub(crate) Ferrazio);

impl Inutilizacao {
    /// Inutiliza uma faixa de numeração (números sem uso).
    ///
    /// Declara à SEFAZ que uma faixa de numeração não será usada.
    ///
    /// É obrigação legal, não limpeza: a numeração precisa ser contínua, e um buraco
    /// deixado por falha de emissão tem de ser justificado. Faixa inutilizada não volta
    /// a ser usável.
    ///
    /// Rota: `POST /v1/fiscal/inutilizations`
    #[inline]
    pub fn inutilize(&self, body: &InutilizeRangeBody) -> ops::InutilizacaoInutilize {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/inutilizations", &[]);
        call.set_json(body);
        ops::InutilizacaoInutilize(call)
    }

    /// Lista as faixas inutilizadas do tenant com paginação por cursor.
    ///
    /// Lista as faixas inutilizadas do tenant com paginação por cursor opaco, que é o
    /// que documenta cada descontinuidade da numeração.
    ///
    /// Rota: `GET /v1/fiscal/inutilizations`
    #[inline]
    pub fn list(&self) -> ops::InutilizacaoList {
        ops::InutilizacaoList(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/inutilizations",
            &[],
        ))
    }
}

/// Rotas de `fiscal.nfs_e`. Acesso: `fz.fiscal().nfs_e()`.
#[derive(Debug, Clone)]
pub struct NfsE(pub(crate) Ferrazio);

impl NfsE {
    /// Cancela uma NFS-e autorizada (evento de cancelamento no Sefin Nacional).
    ///
    /// Assina o evento com o certificado do prestador e envia na hora. Repetir o
    /// pedido é seguro: nota já cancelada volta como está, e um envio sem
    /// resposta é conferido no Sefin antes de assinar outro.
    ///
    /// - `id`: NFS-e
    ///
    /// Rota: `POST /v1/fiscal/service-invoices/{id}/cancel`
    #[inline]
    pub fn cancel(&self, id: &str, body: &CancelServiceInvoiceBody) -> Call<ServiceInvoiceDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/fiscal/service-invoices/{id}/cancel",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Baixa o DANFSe (PDF) de uma NFS-e autorizada.
    ///
    /// O PDF é montado do XML autorizado, no leiaute da NT 008. Nota ainda não
    /// autorizada responde 404 igual a nota inexistente.
    ///
    /// - `id`: NFS-e
    ///
    /// Rota: `GET /v1/fiscal/service-invoices/{id}/danfse`
    #[inline]
    pub fn get_danfse(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/fiscal/service-invoices/{id}/danfse",
            &[&id],
        )
    }

    /// Consulta os parâmetros municipais da NFS-e Nacional no ADN.
    ///
    /// Mostra se o município tem convênio com a NFS-e Nacional e, com o NBS, as
    /// alíquotas vigentes na competência. É só informativo: a emissão não depende
    /// desta consulta. Usa o certificado do prestador (mTLS com o ADN).
    ///
    /// Rota: `GET /v1/fiscal/service-invoices/municipal-parameters`
    #[inline]
    pub fn get_municipal_parameters(&self, environment: &str) -> ops::NfsEGetMunicipalParameters {
        let mut call = Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/service-invoices/municipal-parameters",
            &[],
        );
        call.set_query("environment", &environment);
        ops::NfsEGetMunicipalParameters(call)
    }

    /// Retorna uma NFS-e pelo id.
    ///
    /// Devolve a nota com o estado atual: pendente, assinada, autorizada ou
    /// recusada, com as mensagens do Sefin.
    ///
    /// - `id`: NFS-e
    ///
    /// Rota: `GET /v1/fiscal/service-invoices/{id}`
    #[inline]
    pub fn get_one(&self, id: &str) -> Call<ServiceInvoiceDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/service-invoices/{id}",
            &[&id],
        )
    }

    /// O pedido de emissão de uma NFS-e, como o serviço o aceitou.
    ///
    /// É o que a tela usa para abrir a substituição já preenchida.
    ///
    /// - `id`: NFS-e
    ///
    /// Rota: `GET /v1/fiscal/service-invoices/{id}/payload`
    #[inline]
    pub fn get_payload(&self, id: &str) -> Call<DocumentPayloadDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/service-invoices/{id}/payload",
            &[&id],
        )
    }

    /// Baixa o XML de uma NFS-e autorizada.
    ///
    /// Devolve o XML que o Sefin gerou, byte a byte. Nota ainda não autorizada
    /// responde 404 igual a nota inexistente: a existência não vaza.
    ///
    /// - `id`: NFS-e
    ///
    /// Rota: `GET /v1/fiscal/service-invoices/{id}/xml`
    #[inline]
    pub fn get_xml(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/fiscal/service-invoices/{id}/xml",
            &[&id],
        )
    }

    /// Emite uma NFS-e Nacional (aceita e enfileira; acompanhe por `GET`).
    ///
    /// Permissão `fiscal.documento.emitir`, módulo pago `fiscal`. Responde 202
    /// com a nota em `pending`; consulte `GET /v1/fiscal/service-invoices/{id}`
    /// até um estado final (`authorized` ou `rejected`), ou assine os webhooks
    /// `fiscal.nfse.authorized` e `fiscal.nfse.rejected`. Com o Sefin fora,
    /// `awaiting_authorizer` fica `true` e a nota segue sozinha quando ele voltar.
    ///
    /// Confere o pedido inteiro contra o cadastro do prestador antes de gastar
    /// número: o que o leiaute recusaria por forma volta aqui, na hora. Aceito, o
    /// número fica reservado e a DPS vai para o Sefin Nacional fora do caminho da
    /// requisição. Sem resposta conclusiva do Sefin a nota não é reenviada às
    /// cegas: a plataforma pergunta pela DPS antes.
    ///
    /// Rota: `POST /v1/fiscal/service-invoices`
    #[inline]
    pub fn issue(&self, body: &IssueServiceInvoiceBody) -> Call<ServiceInvoiceDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/service-invoices", &[]);
        call.set_json(body);
        call
    }

    /// Lista as NFS-e do tenant com paginação por cursor.
    ///
    /// Mais recentes primeiro, com paginação por cursor opaco.
    ///
    /// Rota: `GET /v1/fiscal/service-invoices`
    #[inline]
    pub fn list(&self) -> ops::NfsEList {
        ops::NfsEList(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/service-invoices",
            &[],
        ))
    }
}

/// Rotas de `fiscal.perfis_de_produto`. Acesso: `fz.fiscal().perfis_de_produto()`.
#[derive(Debug, Clone)]
pub struct PerfisDeProduto(pub(crate) Ferrazio);

impl PerfisDeProduto {
    /// Retorna a versão corrente de um perfil pela identidade estável.
    ///
    /// Devolve a versão corrente do perfil pela identidade estável dele.
    ///
    /// A identidade não muda quando uma versão nova é criada, e é por isso que o
    /// cadastro do produto pode apontar para o perfil sem ter de ser reapontado a cada
    /// revisão.
    ///
    /// - `profile_id`: Identidade estável do perfil
    ///
    /// Rota: `GET /v1/fiscal/product-profiles/{profile_id}`
    #[inline]
    pub fn get_one(&self, profile_id: &str) -> Call<ProductProfileDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/product-profiles/{profile_id}",
            &[&profile_id],
        )
    }

    /// Lista as versões correntes (não arquivadas) dos perfis do tenant (keyset).
    ///
    /// Lista as versões correntes, sem as arquivadas, dos perfis do tenant, com
    /// paginação keyset.
    ///
    /// Rota: `GET /v1/fiscal/product-profiles`
    #[inline]
    pub fn list(&self) -> ops::PerfisDeProdutoList {
        ops::PerfisDeProdutoList(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/product-profiles",
            &[],
        ))
    }

    /// Cria um perfil novo (sem `profile_id`) ou uma nova versão (com `profile_id`).
    ///
    /// Sem `profile_id` cria um perfil novo; com `profile_id` cria uma **versão nova**
    /// do perfil existente.
    ///
    /// Perfil fiscal de produto é o conjunto NCM, CFOP e tributos que a emissão usa por
    /// referência. Ele é versionado porque a nota emitida ontem precisa continuar
    /// explicável com a regra de ontem, mesmo depois de a regra mudar.
    ///
    /// Rota: `POST /v1/fiscal/product-profiles`
    #[inline]
    pub fn upsert(&self, body: &UpsertProductProfileBody) -> Call<ProductProfileDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/product-profiles", &[]);
        call.set_json(body);
        call
    }
}

/// Rotas de `fiscal.reforma_tributaria`. Acesso: `fz.fiscal().reforma_tributaria()`.
#[derive(Debug, Clone)]
pub struct ReformaTributaria(pub(crate) Ferrazio);

impl ReformaTributaria {
    /// Livro de CBS e IBS de um mês, para conferir a apuração assistida.
    ///
    /// Soma o que os documentos destacaram: saídas e devoluções emitidas como
    /// débito, notas recebidas (devoluções recebidas à parte) e entradas próprias
    /// como crédito declarado. Não
    /// decide se o crédito é apropriável e não substitui a apuração oficial.
    /// `has_gaps` avisa quando há nota sem os grupos da Reforma ou nota recebida de
    /// que só se tem o resumo.
    ///
    /// Rota: `GET /v1/fiscal/tax/ledger`
    #[inline]
    pub fn get_ledger(&self, month: &str, environment: &str) -> ops::ReformaTributariaGetLedger {
        let mut call = Call::json(&self.0, Method::GET, "/v1/fiscal/tax/ledger", &[]);
        call.set_query("month", &month);
        call.set_query("environment", &environment);
        ops::ReformaTributariaGetLedger(call)
    }

    /// As notas por trás de um lado do livro de CBS e IBS.
    ///
    /// Uma origem por chamada (`issued` ou `received`), mais recente primeiro. Usa
    /// os mesmos filtros do livro: somar todas as páginas dá o número do livro.
    ///
    /// Rota: `GET /v1/fiscal/tax/ledger/documents`
    #[inline]
    pub fn list_documents(
        &self,
        month: &str,
        environment: &str,
        source: &str,
    ) -> ops::ReformaTributariaListDocuments {
        let mut call = Call::json(&self.0, Method::GET, "/v1/fiscal/tax/ledger/documents", &[]);
        call.set_query("month", &month);
        call.set_query("environment", &environment);
        call.set_query("source", &source);
        ops::ReformaTributariaListDocuments(call)
    }

    /// Busca na tabela oficial de `cClassTrib` do IBS e da CBS.
    ///
    /// Só os códigos vigentes e aceitos em NF-e ou NFC-e, em ordem de código. É o
    /// que o seletor do perfil de produto consulta; o perfil recusa código fora
    /// desta tabela.
    ///
    /// Rota: `GET /v1/fiscal/tax/classifications`
    #[inline]
    pub fn search_classifications(&self) -> ops::ReformaTributariaSearchClassifications {
        ops::ReformaTributariaSearchClassifications(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/tax/classifications",
            &[],
        ))
    }
}

/// Rotas de `fiscal.tabela_do_ibpt`. Acesso: `fz.fiscal().tabela_do_ibpt()`.
#[derive(Debug, Clone)]
pub struct TabelaDoIbpt(pub(crate) Ferrazio);

impl TabelaDoIbpt {
    /// Importa o CSV do IBPT de uma UF.
    ///
    /// O arquivo inteiro é conferido antes de gravar: uma linha ruim recusa o
    /// arquivo todo e nada muda. A tabela mais nova da UF passa a valer na emissão;
    /// a anterior fica guardada como `superseded`.
    ///
    /// Rota: `POST /v1/fiscal/tax/ibpt/imports`
    #[inline]
    pub fn import_table(&self, body: &ImportIbptTableBody) -> Call<IbptTableImportedDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/tax/ibpt/imports", &[]);
        call.set_json(body);
        call
    }

    /// Lista as tabelas do IBPT carregadas na plataforma.
    ///
    /// A emissão usa, para a UF do emitente, a tabela cuja vigência cobre a data
    /// da nota; sem ela, a nota sai sem o valor aproximado e com aviso.
    ///
    /// Rota: `GET /v1/fiscal/tax/ibpt/tables`
    #[inline]
    pub fn list_tables(&self) -> ops::TabelaDoIbptListTables {
        ops::TabelaDoIbptListTables(Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/tax/ibpt/tables",
            &[],
        ))
    }
}

/// Rotas de `fiscal.tax`. Acesso: `fz.fiscal().tax()`.
#[derive(Debug, Clone)]
pub struct Tax(pub(crate) Ferrazio);

impl Tax {
    /// O cálculo que produziu os grupos IBS/CBS/IS de uma nota emitida em modo
    /// cálculo - com a **proveniência** e o que divergiu do informado.
    ///
    /// Devolve o cálculo que produziu os grupos da reforma naquela nota, com a
    /// **proveniência** de cada número e o que divergiu do informado.
    ///
    /// É o que torna o motor auditável: sem dizer de onde veio cada alíquota e cada
    /// base, uma divergência é indistinguível de erro de digitação.
    ///
    /// - `id`: ID do documento fiscal
    ///
    /// Rota: `GET /v1/fiscal/documents/{id}/tax-snapshot`
    #[inline]
    pub fn document_snapshot(&self, id: &str) -> Call<DocumentTaxSnapshotDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/fiscal/documents/{id}/tax-snapshot",
            &[&id],
        )
    }

    /// Lê o opt-in Beta do Tax Engine para o tenant/organização da sessão.
    ///
    /// Lê a adesão ao Tax Engine em beta para o tenant ou a organização da sessão.
    ///
    /// O motor da reforma opera em modo duplo: ele calcula e compara com o que foi
    /// informado, sem substituir o cálculo oficial. A adesão é explícita justamente
    /// porque o resultado ainda não tem valor fiscal.
    ///
    /// Rota: `GET /v1/fiscal/tax/settings`
    #[inline]
    pub fn get_settings(&self) -> Call<TaxSettingsDto> {
        Call::json(&self.0, Method::GET, "/v1/fiscal/tax/settings", &[])
    }

    /// Calcula os tributos da Reforma de uma operação (**preview, Beta**).
    ///
    /// Não emite documento nem altera o fiscal - grava só o snapshot do cálculo.
    ///
    /// Rota: `POST /v1/fiscal/tax/preview`
    #[inline]
    pub fn preview(&self, body: &PreviewTaxesBody) -> Call<TaxCalculationDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/fiscal/tax/preview", &[]);
        call.set_json(body);
        call
    }

    /// Liga ou desliga o Tax Engine (Beta) para o escopo pedido.
    ///
    /// ⚠️ **Ligar registra um aceite de risco em nome da empresa**: os valores do
    /// motor não têm validade fiscal até revisão de contador. Por isso o corpo tem
    /// de devolver a `terms_version` que o usuário viu - o servidor recusa uma
    /// versão que não seja a corrente.
    ///
    /// Rota: `PUT /v1/fiscal/tax/settings`
    #[inline]
    pub fn put_settings(&self, body: &PutTaxSettingsBody) -> Call<TaxSettingsDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/fiscal/tax/settings", &[]);
        call.set_json(body);
        call
    }
}
