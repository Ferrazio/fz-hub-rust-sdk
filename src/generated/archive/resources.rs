//! Rotas do módulo `archive`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    AccessBody, ChunkedUploadDto, CreateFolderBody, DeleteFolderDto, FileDto, FolderDto, GrantBody,
    GrantsListDto, MoveFileBody, RenameFolderBody, ReviewQuarantineBody, ShareLinkBody,
    ShareLinkDto, ShareLinksListDto, StartChunkedUploadBody, StoragePoliciesDto, StoragePolicyBody,
    StoragePolicyWriteDto, UsageByCategoryDto, VaultDto, VaultFilesUsageDto,
};
use crate::{Call, Ferrazio, RawResponse, Upload};
use reqwest::Method;

/// Rotas de `archive`. Acesso: `fz.archive()`.
#[derive(Debug, Clone)]
pub struct Archive(pub(crate) Ferrazio);

impl Archive {
    /// `DELETE /v1/archive/uploads/{id}`: cancela o envio em partes.
    ///
    /// Apaga as partes ja recebidas e libera a cota reservada.
    ///
    /// - `id`: ID da sessao
    ///
    /// Rota: `DELETE /v1/archive/uploads/{id}`
    #[inline]
    pub fn abort(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/archive/uploads/{id}", &[&id])
    }

    /// `POST /v1/archive/files/{id}/grants` - concede acesso de exceção (view) a org/pessoa.
    ///
    /// Concessão é a exceção pontual à política: dá visualização a uma organização ou
    /// a uma pessoa específica sem afrouxar o escopo do arquivo para todo mundo.
    ///
    /// Conceder a uma organização exige que o CONCEDENTE tenha vínculo com ela. Sem
    /// essa checagem, um membro conseguiria expor o próprio arquivo a uma organização
    /// irmã da qual não faz parte.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `POST /v1/archive/files/{id}/grants`
    #[inline]
    pub fn add_grant(&self, id: &str, body: &GrantBody) -> Call<FileDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/archive/files/{id}/grants",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/archive/uploads/{id}/complete`: conclui o envio em partes.
    ///
    /// O arquivo e montado depois da resposta, pelo mesmo caminho do upload de um
    /// corpo so (tipo real, cifra, cota conferida de novo, quarentena ate a
    /// varredura). Repetir o pedido e seguro: devolve o estado, e depois o
    /// arquivo, sem criar outro.
    ///
    /// - `id`: ID da sessao
    ///
    /// Rota: `POST /v1/archive/uploads/{id}/complete`
    #[inline]
    pub fn complete(&self, id: &str) -> Call<ChunkedUploadDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/archive/uploads/{id}/complete",
            &[&id],
        )
    }

    /// `POST /v1/archive/folders` - cria uma pasta no cofre.
    ///
    /// Pastas são organização do cofre, não fronteira de segurança: o acesso continua
    /// sendo decidido por arquivo, pela política e pelas concessões dele.
    ///
    /// Sem `parent_id` a pasta nasce na raiz do cofre do tenant.
    ///
    /// Rota: `POST /v1/archive/folders`
    #[inline]
    pub fn create_folder(&self, body: &CreateFolderBody) -> Call<FolderDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/archive/folders", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/archive/files/{id}/share-links` - cria um link (public/self) p/ o arquivo.
    ///
    /// Emite um token opaco que compõe a URL de compartilhamento. Dois tipos: `public`
    /// abre para quem tiver o link, sem sessão, e `self` exige sessão da plataforma.
    ///
    /// A expiração é opcional; sem ela o link vale até ser revogado. O token é a
    /// credencial inteira, então tratá-lo como segredo é responsabilidade de quem
    /// compartilha. Quarentena revoga os links do arquivo, e eles não voltam sozinhos
    /// depois de uma liberação: é preciso criar link novo.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `POST /v1/archive/files/{id}/share-links`
    #[inline]
    pub fn create_share_link(&self, id: &str, body: &ShareLinkBody) -> Call<ShareLinkDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/archive/files/{id}/share-links",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// Remove um arquivo do cofre (o `archive` aplica a ACL de delete).
    ///
    /// Remoção lógica: o arquivo vai para a lixeira e continua listável em
    /// `GET /v1/archive/files/trash`, de onde pode ser restaurado. Os bytes só somem
    /// na purga.
    ///
    /// Quem decide se o chamador pode apagar é o `archive`, pela ACL do arquivo.
    /// Arquivo gerenciado pelo sistema (anexo de um título, por exemplo) não sai por
    /// aqui: exige a rota de force.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `DELETE /v1/archive/files/{id}`
    #[inline]
    pub fn delete_file(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/archive/files/{id}", &[&id])
    }

    /// `DELETE /v1/archive/folders/{id}` apaga uma pasta comum.
    ///
    /// Os arquivos da pasta e das subpastas vão para a Lixeira, pelo mesmo caminho
    /// da exclusão de arquivo, e continuam restauráveis (voltam para a raiz, já que
    /// a pasta não existe mais). As pastas saem.
    ///
    /// - `id`: ID da pasta
    ///
    /// Rota: `DELETE /v1/archive/folders/{id}`
    #[inline]
    pub fn delete_folder(&self, id: &str) -> Call<DeleteFolderDto> {
        Call::json(&self.0, Method::DELETE, "/v1/archive/folders/{id}", &[&id])
    }

    /// Baixa um arquivo do cofre (bytes). O `archive` aplica a ACL.
    ///
    /// Não é leitura pura: registra o acesso que alimenta os recentes. O efeito é intencional e leve; ele não serve de prova de
    /// leitura.
    ///
    /// O conteúdo nunca é renderizado no navegador: sai como anexo, com `nosniff` e
    /// CSP que proíbe qualquer recurso. Não existe URL assinada de storage para o
    /// cliente: todo download passa por aqui, e é o `archive` que decide se o
    /// arquivo é servível (dono, política de acesso, concessões e resultado da
    /// varredura de conteúdo).
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `GET /v1/archive/files/{id}`
    #[inline]
    pub fn download(&self, id: &str) -> Call<RawResponse> {
        Call::raw(&self.0, Method::GET, "/v1/archive/files/{id}", &[&id])
    }

    /// `GET /v1/archive/files/{id}/blocked-content`: baixa um arquivo em
    /// quarentena, depois de a tela ter pedido a confirmação de risco. Só arquivo bloqueado passa por aqui; o comum responde 409.
    ///
    /// Os bytes saem do mesmo jeito que no download comum (anexo, `nosniff`, CSP
    /// `sandbox`), com o tipo trocado por `application/octet-stream` no
    /// `archive`: nenhum navegador nem programa abre o arquivo sozinho.
    ///
    /// - `id`: ID do arquivo em quarentena
    ///
    /// Rota: `GET /v1/archive/files/{id}/blocked-content`
    #[inline]
    pub fn download_blocked(&self, id: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/archive/files/{id}/blocked-content",
            &[&id],
        )
    }

    /// `DELETE /v1/archive/files/{id}/force` - força a deleção de um arquivo
    /// **gerenciado** pelo sistema. Restrito a `platform_admin`; o `archive` honra `force` independentemente do flag managed.
    ///
    /// Existe porque arquivo **gerenciado** é anexo de um registro de negócio, e
    /// apagá-lo por engano deixa o registro sem comprovante.
    ///
    /// O `archive` honra o `force` independentemente do vínculo gerenciado, então
    /// quem chama assume a consequência no registro de origem.
    ///
    /// - `id`: ID do arquivo gerenciado
    ///
    /// Rota: `DELETE /v1/archive/files/{id}/force`
    #[inline]
    pub fn force_delete_file(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/archive/files/{id}/force",
            &[&id],
        )
    }

    /// `GET /v1/archive/files/{id}/meta` - metadados (com política de acesso) de um arquivo.
    ///
    /// Devolve o registro do arquivo sem transferir conteúdo: nome, tipo, tamanho,
    /// checksum, dono, pasta e a política de acesso em vigor.
    ///
    /// É a rota para montar tela de propriedades e para conferir o efeito de uma
    /// mudança de acesso sem baixar o arquivo.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `GET /v1/archive/files/{id}/meta`
    #[inline]
    pub fn get_file_meta(&self, id: &str) -> Call<FileDto> {
        Call::json(&self.0, Method::GET, "/v1/archive/files/{id}/meta", &[&id])
    }

    /// `GET /v1/archive/policies` - a política de guarda da organização da sessão.
    ///
    /// "congelar após" e a Lixeira, com padrão e faixa, e as últimas mudanças.
    ///
    /// Rota: `GET /v1/archive/policies`
    #[inline]
    pub fn get_policies(&self) -> Call<StoragePoliciesDto> {
        Call::json(&self.0, Method::GET, "/v1/archive/policies", &[])
    }

    /// `GET /v1/archive/uploads/{id}`: estado do envio em partes.
    ///
    /// Retomar depois de a rede cair: as partes de `received_parts` ja estao no
    /// servidor. Depois da conclusao, `status` sai de `assembling` para
    /// `completed` (com `file`) ou `failed` (com `error_code`).
    ///
    /// - `id`: ID da sessao
    ///
    /// Rota: `GET /v1/archive/uploads/{id}`
    #[inline]
    pub fn get_upload(&self, id: &str) -> Call<ChunkedUploadDto> {
        Call::json(&self.0, Method::GET, "/v1/archive/uploads/{id}", &[&id])
    }

    /// `GET /v1/archive/usage` - quanto cada categoria de arquivo ocupa.
    ///
    /// pessoa ver o que mais consome o espaço dela (o cache de foto de perfil, as
    /// notas fiscais, os PDFs que ela subiu).
    ///
    /// Rota: `GET /v1/archive/usage`
    #[inline]
    pub fn get_usage(&self) -> Call<UsageByCategoryDto> {
        Call::json(&self.0, Method::GET, "/v1/archive/usage", &[])
    }

    /// `GET /v1/archive/vault` - cofre do tenant (quota + estado).
    ///
    /// Cofre é a raiz do armazenamento do tenant: traz a quota contratada em bytes
    /// (`0` significa sem limite) e o estado atual.
    ///
    /// Não diz onde os bytes moram. Provedor, bucket e região são decisão de operação
    /// e não pertencem ao contrato público; o campo que expunha isso foi
    /// removido de propósito, pela mesma razão que proíbe URL assinada ao cliente.
    ///
    /// Rota: `GET /v1/archive/vault`
    #[inline]
    pub fn get_vault(&self) -> Call<VaultDto> {
        Call::json(&self.0, Method::GET, "/v1/archive/vault", &[])
    }

    /// `GET /v1/archive/vault-files/usage`: espaço dos cofres de segredos.
    ///
    /// É o que a pasta "Cofre" do Files mostra: quanto os arquivos dos cofres
    /// ocupam no armazenamento da conta. O Files não lista nem abre arquivo de
    /// cofre; quem quer ver os arquivos entra na ferramenta Cofres. Exige
    /// `vault.read`.
    ///
    /// Rota: `GET /v1/archive/vault-files/usage`
    #[inline]
    pub fn get_vault_files_usage(&self) -> Call<VaultFilesUsageDto> {
        Call::json(&self.0, Method::GET, "/v1/archive/vault-files/usage", &[])
    }

    /// Lista arquivos do cofre (filtrados pela ACL do `archive`).
    ///
    /// Lista o que o chamador pode ver dentro do tenant da sessão, já filtrado pela
    /// ACL do `archive`: a listagem não é um índice do cofre inteiro.
    ///
    /// Paginação é keyset por cursor opaco (`page_token`), nunca offset.
    ///
    /// Rota: `GET /v1/archive/files`
    #[inline]
    pub fn list(&self) -> ops::List {
        ops::List(Call::json(&self.0, Method::GET, "/v1/archive/files", &[]))
    }

    /// `GET /v1/archive/files/blocked`: os arquivos bloqueados que a sessão vê.
    ///
    /// A quarentena do lado de quem tem o arquivo. Cada um diz quando
    /// foi bloqueado e quando sai de vez; o dono decide antes disso entre baixar
    /// (com o aviso de risco) e excluir.
    ///
    /// Rota: `GET /v1/archive/files/blocked`
    #[inline]
    pub fn list_blocked(&self) -> ops::ListBlocked {
        ops::ListBlocked(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/blocked",
            &[],
        ))
    }

    /// `GET /v1/archive/files/trash` - lista os arquivos soft-deletados do usuário.
    ///
    /// Lista a lixeira do chamador: arquivos removidos logicamente, que ainda ocupam
    /// armazenamento e podem voltar por `POST /v1/archive/files/{id}/restore`.
    ///
    /// Apagar não libera byte nenhum, e é isso que torna a lixeira restaurável. Quem
    /// libera espaço é a purga.
    ///
    /// Rota: `GET /v1/archive/files/trash`
    #[inline]
    pub fn list_deleted(&self) -> ops::ListDeleted {
        ops::ListDeleted(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/trash",
            &[],
        ))
    }

    /// `GET /v1/archive/folders` - lista as subpastas diretas de `parent_id` (raiz se vazio).
    ///
    /// Lista as subpastas DIRETAS de `parent_id`, um nível por vez; sem `parent_id`
    /// lista a raiz. Não devolve a árvore inteira, para que o custo da chamada não
    /// cresça com o tamanho do cofre.
    ///
    /// Rota: `GET /v1/archive/folders`
    #[inline]
    pub fn list_folders(&self) -> ops::ListFolders {
        ops::ListFolders(Call::json(&self.0, Method::GET, "/v1/archive/folders", &[]))
    }

    /// `GET /v1/archive/files/{id}/grants` - lista as concessões de exceção do arquivo.
    ///
    /// Lista as concessões pontuais em vigor no arquivo, com o sujeito de cada uma
    /// (organização ou pessoa).
    ///
    /// É a resposta para a pergunta que a política sozinha não responde: além de quem
    /// enxerga pelo escopo, quem mais recebeu acesso e por qual exceção.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `GET /v1/archive/files/{id}/grants`
    #[inline]
    pub fn list_grants(&self, id: &str) -> Call<GrantsListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/{id}/grants",
            &[&id],
        )
    }

    /// `GET /v1/archive/files/managed` - arquivos gerenciados (anexos do sistema).
    ///
    /// Lista os arquivos que o sistema anexou a um registro de negócio (título a
    /// pagar ou a receber, documento fiscal), em oposição aos que o usuário subiu por
    /// conta própria.
    ///
    /// São os que a remoção comum recusa: apagar um anexo gerenciado deixa o registro
    /// de origem sem comprovante, e por isso exige a rota de force, restrita ao
    /// operador.
    ///
    /// Rota: `GET /v1/archive/files/managed`
    #[inline]
    pub fn list_managed(&self) -> ops::ListManaged {
        ops::ListManaged(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/managed",
            &[],
        ))
    }

    /// `GET /v1/archive/files/trash/purges` - registro de arquivos apagados de vez.
    ///
    /// Da organização da sessão: quem mandou para a lixeira, quem apagou,
    /// quando e por quê (`manual`, `system` ou `retention`). O gerenciado da
    /// organização aparece para todos dela; o resto, para o dono e para quem
    /// excluiu ou apagou.
    ///
    /// Rota: `GET /v1/archive/files/trash/purges`
    #[inline]
    pub fn list_purges(&self) -> ops::ListPurges {
        ops::ListPurges(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/trash/purges",
            &[],
        ))
    }

    /// `GET /v1/archive/quarantine` - fila de revisão: arquivos bloqueados pela
    /// varredura de conteúdo. Restrito a `platform_admin`.
    ///
    /// Fila de revisão humana do pipeline de segurança de arquivos: tudo que a
    /// varredura de conteúdo bloqueou fica aqui, sem ser servido a ninguém, até que
    /// alguém decida.
    ///
    /// Rota: `GET /v1/archive/quarantine`
    #[inline]
    pub fn list_quarantined(&self) -> ops::ListQuarantined {
        ops::ListQuarantined(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/quarantine",
            &[],
        ))
    }

    /// `GET /v1/archive/quarantine/{id}/reviews` - histórico de decisões de um
    /// arquivo. Restrito a `platform_admin`.
    ///
    /// Histórico completo das decisões tomadas sobre um arquivo em quarentena: quem
    /// decidiu, quando, com que motivo, e contra qual checksum e veredito.
    ///
    /// A liberação vale para a tripla (arquivo, checksum, veredito), então o histórico
    /// é o que explica por que um arquivo liberado ontem pode estar bloqueado hoje:
    /// bastam os bytes mudarem ou uma revarredura piorar o veredito.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `GET /v1/archive/quarantine/{id}/reviews`
    #[inline]
    pub fn list_quarantine_reviews(&self, id: &str) -> ops::ListQuarantineReviews {
        ops::ListQuarantineReviews(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/quarantine/{id}/reviews",
            &[&id],
        ))
    }

    /// `GET /v1/archive/files/recent` - últimos arquivos abertos pelo caller.
    ///
    /// Últimos arquivos abertos pelo próprio chamador, para a tela inicial do cofre.
    /// É pessoal por construção: não revela atividade de outros membros.
    ///
    /// Rota: `GET /v1/archive/files/recent`
    #[inline]
    pub fn list_recent(&self) -> ops::ListRecent {
        ops::ListRecent(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/recent",
            &[],
        ))
    }

    /// `GET /v1/archive/files/shared` - arquivos visíveis ao caller mas de outro dono.
    ///
    /// Lista o que o chamador enxerga mas não é dele: arquivo de outro dono que chega
    /// até ele por escopo da política ou por concessão pontual.
    ///
    /// É o complemento de `GET /v1/archive/files`, que mistura os dois casos.
    ///
    /// Rota: `GET /v1/archive/files/shared`
    #[inline]
    pub fn list_shared(&self) -> ops::ListShared {
        ops::ListShared(Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/shared",
            &[],
        ))
    }

    /// `GET /v1/archive/files/{id}/share-links` - lista os links ativos do arquivo.
    ///
    /// Lista os links ativos do arquivo, com tipo e expiração de cada um.
    ///
    /// O token completo é a credencial de acesso; esta rota é a forma de auditar
    /// quantas portas o arquivo tem abertas antes de revogar alguma.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `GET /v1/archive/files/{id}/share-links`
    #[inline]
    pub fn list_share_links(&self, id: &str) -> Call<ShareLinksListDto> {
        Call::json(
            &self.0,
            Method::GET,
            "/v1/archive/files/{id}/share-links",
            &[&id],
        )
    }

    /// `POST /v1/archive/files/{id}/move` - move o arquivo para uma pasta (raiz se vazio).
    ///
    /// Muda a pasta do arquivo. Corpo com pasta vazia move para a raiz do cofre.
    ///
    /// Mover não altera política de acesso, concessões nem links: pasta é organização,
    /// não permissão.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `POST /v1/archive/files/{id}/move`
    #[inline]
    pub fn move_file(&self, id: &str, body: &MoveFileBody) -> Call<FileDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/archive/files/{id}/move", &[&id]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/archive/files/{id}/purge` - purga definitiva (blob + metadata) de
    /// um arquivo na lixeira. Só o dono; irreversível.
    ///
    /// Apaga o conteúdo e o registro em definitivo. É a única operação do cofre que
    /// libera armazenamento, e é irreversível: não há restauração depois dela.
    ///
    /// Restrita ao dono e só vale para arquivo que já está na lixeira, para que a
    /// remoção acidental sempre tenha um passo de arrependimento antes.
    ///
    /// - `id`: ID do arquivo na lixeira
    ///
    /// Rota: `DELETE /v1/archive/files/{id}/purge`
    #[inline]
    pub fn purge_file(&self, id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/archive/files/{id}/purge",
            &[&id],
        )
    }

    /// `PUT /v1/archive/uploads/{id}/parts/{index}`: manda uma parte.
    ///
    /// A parte e conferida pelo tamanho e pelo SHA-256 antes de contar. A mesma
    /// parte de novo com o mesmo hash e aceita sem regravar; com outro hash, troca
    /// a anterior.
    ///
    /// - `id`: ID da sessao
    /// - `index`: Indice da parte, a partir de 0
    ///
    /// Rota: `PUT /v1/archive/uploads/{id}/parts/{index}`
    #[inline]
    pub fn put_part(
        &self,
        id: &str,
        index: i32,
        content: impl Into<Upload>,
        sha256: &str,
    ) -> Call<ChunkedUploadDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/archive/uploads/{id}/parts/{index}",
            &[&id, &index],
        );
        call.set_upload(content.into());
        call.set_query("sha256", &sha256);
        call
    }

    /// `DELETE /v1/archive/files/{id}/grants/{grant_id}` - revoga uma concessão.
    ///
    /// Revoga uma concessão pontual pelo id dela. A política de acesso do arquivo não
    /// muda: quem enxergava o arquivo pelo escopo continua enxergando.
    ///
    /// Operação idempotente: concessão já revogada devolve o mesmo 200 da primeira
    /// chamada. Concessão que nunca existiu neste arquivo é indistinguível de
    /// concessão de outro tenant, e as duas respondem 404.
    ///
    /// - `id`: ID do arquivo
    /// - `grant_id`: ID da concessão
    ///
    /// Rota: `DELETE /v1/archive/files/{id}/grants/{grant_id}`
    #[inline]
    pub fn remove_grant(&self, id: &str, grant_id: &str) -> Call<FileDto> {
        Call::json(
            &self.0,
            Method::DELETE,
            "/v1/archive/files/{id}/grants/{grant_id}",
            &[&id, &grant_id],
        )
    }

    /// `PATCH /v1/archive/folders/{id}` - renomeia uma pasta.
    ///
    /// Renomeia a pasta. Só o nome muda: os arquivos continuam nela, com as mesmas
    /// políticas, concessões e links.
    ///
    /// - `id`: ID da pasta
    ///
    /// Rota: `PATCH /v1/archive/folders/{id}`
    #[inline]
    pub fn rename_folder(&self, id: &str, body: &RenameFolderBody) -> Call<FolderDto> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/archive/folders/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/archive/files/{id}/thaw-request`: pede a recuperação de um
    /// arquivo congelado.
    ///
    /// Arquivo guardado há mais de um ano vai para o cofre de congelamento e deixa
    /// de abrir na hora. Este pedido registra quem pediu e quando, para o suporte
    /// cotar a taxa de recuperação pelo canal oficial; depois do pagamento, o
    /// arquivo volta a abrir.
    ///
    /// Quem pode ver o arquivo pode pedir. Pedir de novo devolve o pedido que já
    /// está aberto, sem criar outro.
    ///
    /// - `id`: ID do arquivo congelado
    ///
    /// Rota: `POST /v1/archive/files/{id}/thaw-request`
    #[inline]
    pub fn request_file_thaw(&self, id: &str) -> Call<FileDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/archive/files/{id}/thaw-request",
            &[&id],
        )
    }

    /// `GET /v1/archive/public/{token}` - resolve um link **público** (anônimo) e
    /// devolve os bytes. O `archive` valida o token + a política `public`.
    ///
    /// Resolve um link `public` e devolve os bytes para quem não tem sessão na
    /// plataforma: é o único caminho anônimo do cofre. O conteúdo sai com as
    /// mesmas defesas do download autenticado (anexo, `nosniff`, CSP restritiva), e
    /// arquivo em quarentena não é servido.
    ///
    /// - `token`: Token opaco do link público
    ///
    /// Rota: `GET /v1/archive/public/{token}` (pública)
    #[inline]
    pub fn resolve_public(&self, token: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/archive/public/{token}",
            &[&token],
        )
        .public()
    }

    /// Link direto de mídia do link público.
    ///
    /// Serve os bytes da mídia do link público sem a página de download, para tocar
    /// ou embutir em outro site. O tipo é provado pelos primeiros bytes; o que não
    /// for mídia da lista responde `415`.
    ///
    /// - `token`: Token do link público
    ///
    /// Rota: `GET /v1/archive/public/{token}/raw` (pública)
    #[inline]
    pub fn resolve_public_raw(&self, token: &str) -> Call<RawResponse> {
        Call::raw(
            &self.0,
            Method::GET,
            "/v1/archive/public/{token}/raw",
            &[&token],
        )
        .public()
    }

    /// `POST /v1/archive/files/{id}/restore` - restaura um arquivo da lixeira.
    ///
    /// Tira o arquivo da lixeira e o devolve ao estado anterior, na mesma pasta e com
    /// as mesmas políticas e concessões.
    ///
    /// Só funciona enquanto o arquivo estiver na lixeira: depois da purga não há o que
    /// restaurar.
    ///
    /// - `id`: ID do arquivo na lixeira
    ///
    /// Rota: `POST /v1/archive/files/{id}/restore`
    #[inline]
    pub fn restore_file(&self, id: &str) -> Call<FileDto> {
        Call::json(
            &self.0,
            Method::POST,
            "/v1/archive/files/{id}/restore",
            &[&id],
        )
    }

    /// `POST /v1/archive/quarantine/{id}/review` - decide sobre um arquivo em
    /// quarentena. Restrito a `platform_admin`.
    ///
    /// A liberação vale para a tripla (arquivo, checksum, veredito): trocar os bytes
    /// invalida a decisão, e um veredito **pior** numa revarredura futura bloqueia
    /// de novo. Os links de compartilhamento revogados pela quarentena **não**
    /// voltam - o dono cria um link novo.
    ///
    /// - `id`: ID do arquivo em quarentena
    ///
    /// Rota: `POST /v1/archive/quarantine/{id}/review`
    #[inline]
    pub fn review_quarantine(&self, id: &str, body: &ReviewQuarantineBody) -> Call<FileDto> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/archive/quarantine/{id}/review",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/archive/files/{id}/share-links/{link_id}` - revoga um link.
    ///
    /// Invalida o token imediatamente: acessos em andamento pelo link param, e a URL
    /// compartilhada deixa de resolver.
    ///
    /// Revogar não afeta a política de acesso nem as concessões do arquivo: quem já
    /// enxergava por sessão continua enxergando.
    ///
    /// - `id`: ID do arquivo
    /// - `link_id`: ID do link de compartilhamento
    ///
    /// Rota: `DELETE /v1/archive/files/{id}/share-links/{link_id}`
    #[inline]
    pub fn revoke_share_link(&self, id: &str, link_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/archive/files/{id}/share-links/{link_id}",
            &[&id, &link_id],
        )
    }

    /// `PUT /v1/archive/files/{id}/access` - define visibilidade × escopo do arquivo.
    ///
    /// A política tem dois eixos independentes: visibilidade (`public` ou `private`)
    /// e escopo (`owner`, `people`, `organization` ou `tenant`). O escopo
    /// `organization` exige dizer qual, e essa organização passa pela checagem de
    /// vínculo do chamador: apontar uma organização irmã da qual ele não participa é
    /// recusado, porque senão abriria um caminho de leitura que o dono nunca
    /// autorizou.
    ///
    /// Substitui a política inteira, não faz merge. Concessões pontuais continuam
    /// valendo e são geridas pelas rotas de grants.
    ///
    /// - `id`: ID do arquivo
    ///
    /// Rota: `PUT /v1/archive/files/{id}/access`
    #[inline]
    pub fn set_access(&self, id: &str, body: &AccessBody) -> Call<FileDto> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/archive/files/{id}/access",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `PUT /v1/archive/policies` - grava os prazos de um escopo da organização.
    ///
    /// Na organização da sessão, com o histórico na mesma
    /// transação. Nada é apagado na
    /// hora: o efeito sai na varredura seguinte, e a resposta diz quantos arquivos
    /// ela vai mandar para a Lixeira e quantos vai apagar dela. Com `dry_run`, só
    /// a contagem, sem gravar.
    ///
    /// Rota: `PUT /v1/archive/policies`
    #[inline]
    pub fn set_policy(&self, body: &StoragePolicyBody) -> Call<StoragePolicyWriteDto> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/archive/policies", &[]);
        call.set_json(body);
        call
    }

    /// `POST /v1/archive/uploads`: abre um envio em partes no Files.
    ///
    /// Para arquivo grande (acima do teto do upload de um corpo so). Confere nome,
    /// pasta, teto e cota antes de qualquer byte; a cota fica reservada enquanto a
    /// sessao esta aberta. A sessao parada vence em um dia e e apagada com as
    /// partes.
    ///
    /// Rota: `POST /v1/archive/uploads`
    #[inline]
    pub fn start(&self, body: &StartChunkedUploadBody) -> Call<ChunkedUploadDto> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/archive/uploads", &[]);
        call.set_json(body);
        call
    }

    /// Faz upload de um arquivo ao cofre (corpo = bytes; Content-Type = tipo do arquivo).
    ///
    /// O corpo é lido em **fluxo** e repassado como client-stream ao `archive`
    /// : a primeira mensagem carrega a metadata, as seguintes só
    /// bytes.
    ///
    /// Rota: `POST /v1/archive/files`
    #[inline]
    pub fn upload(&self, content: impl Into<Upload>, name: &str) -> ops::UploadCall {
        let mut call = Call::json(&self.0, Method::POST, "/v1/archive/files", &[]);
        call.set_upload(content.into());
        call.set_query("name", &name);
        ops::UploadCall(call)
    }
}
