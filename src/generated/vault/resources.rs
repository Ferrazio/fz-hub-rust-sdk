//! Rotas do módulo `vault`.
// Gerado por scripts/generate.ts. Não edite.

use super::ops;
use super::{
    VaultAuthorization, VaultAuthorizeBody, VaultCreateBody, VaultDetail, VaultFile,
    VaultFileCheck, VaultFileCheckBody, VaultFileReplaceBody, VaultFileUploadBody, VaultMember,
    VaultMemberSetBody, VaultSummary, VaultUpdateBody, VaultValue, VaultValueCreateBody,
    VaultValueRotateBody, VaultValueSetBody,
};
use crate::{Call, Ferrazio};
use reqwest::Method;

/// Rotas de `vault`. Acesso: `fz.vault()`.
#[derive(Debug, Clone)]
pub struct Vault(pub(crate) Ferrazio);

impl Vault {
    /// Rotas de `vault.files`.
    pub fn files(&self) -> Files {
        Files(self.0.clone())
    }

    /// Rotas de `vault.members`.
    pub fn members(&self) -> Members {
        Members(self.0.clone())
    }

    /// Rotas de `vault.values`.
    pub fn values(&self) -> Values {
        Values(self.0.clone())
    }

    /// Rotas de `vault.vaults`.
    pub fn vaults(&self) -> Vaults {
        Vaults(self.0.clone())
    }
}

/// Rotas de `vault.files`. Acesso: `fz.vault().files()`.
#[derive(Debug, Clone)]
pub struct Files(pub(crate) Ferrazio);

impl Files {
    /// `POST /v1/vault/vaults/{id}/files/check` - confere um arquivo antes de
    /// guardar.
    ///
    /// Abre com a senha, lê o certificado ou a chave e devolve o que achou com os
    /// avisos. Nada é guardado e a senha não fica. Decodificado aqui como na
    /// subida. ⚠️ Rota com teto de corpo próprio: ver
    /// `VAULT_FILE_BODY_LIMIT_BYTES`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `POST /v1/vault/vaults/{id}/files/check`
    #[inline]
    pub fn check_file(&self, id: &str, body: &VaultFileCheckBody) -> Call<VaultFileCheck> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vault/vaults/{id}/files/check",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/vault/files/{id}` - apaga um arquivo seguro.
    ///
    /// Exige papel `admin` no cofre do arquivo.
    ///
    /// - `id`: ID do arquivo (Snowflake)
    ///
    /// Rota: `DELETE /v1/vault/files/{id}`
    #[inline]
    pub fn delete_file(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vault/files/{id}", &[&id])
    }

    /// `GET /v1/vault/files` - a pasta "Cofre" do Files (keyset).
    ///
    /// Só metadados: nenhuma rota devolve os bytes.
    ///
    /// Rota: `GET /v1/vault/files`
    #[inline]
    pub fn list_files(&self) -> ops::FilesListFiles {
        ops::FilesListFiles(Call::json(&self.0, Method::GET, "/v1/vault/files", &[]))
    }

    /// `PUT /v1/vault/files/{id}` - troca o arquivo por uma versão nova.
    ///
    /// - `id`: ID do arquivo (Snowflake)
    ///
    /// Rota: `PUT /v1/vault/files/{id}`
    #[inline]
    pub fn replace_file(&self, id: &str, body: &VaultFileReplaceBody) -> Call<VaultFile> {
        let mut call = Call::json(&self.0, Method::PUT, "/v1/vault/files/{id}", &[&id]);
        call.set_json(body);
        call
    }

    /// `POST /v1/vault/vaults/{id}/files` - guarda um arquivo seguro.
    ///
    /// ⚠️ Uma das duas rotas com teto de corpo maior que o de API: ver
    /// `VAULT_FILE_BODY_LIMIT_BYTES`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `POST /v1/vault/vaults/{id}/files`
    #[inline]
    pub fn upload_file(&self, id: &str, body: &VaultFileUploadBody) -> Call<VaultFile> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vault/vaults/{id}/files", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `vault.members`. Acesso: `fz.vault().members()`.
#[derive(Debug, Clone)]
pub struct Members(pub(crate) Ferrazio);

impl Members {
    /// `POST /v1/vault/vaults/{id}/authorizations` - autoriza um consumidor (ou
    /// `*`, todos) de uma ferramenta a usar o cofre.
    ///
    /// Ferramentas: `flow`, `hooks`, `mailer`, `fiscal`, `etl` e `iam`. Consumidor ligado sem
    /// autorização fica como pedido, e o uso é recusado com `vault_not_authorized`
    /// até alguém autorizar. Exige papel `admin`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `POST /v1/vault/vaults/{id}/authorizations`
    #[inline]
    pub fn authorize(&self, id: &str, body: &VaultAuthorizeBody) -> Call<VaultAuthorization> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vault/vaults/{id}/authorizations",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/vault/vaults/{id}/members/{user_id}` - tira uma pessoa do cofre.
    ///
    /// Exige papel `admin`. Tirar o último admin é recusado com 412 `last_admin`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    /// - `user_id`: ID do usuario (Snowflake)
    ///
    /// Rota: `DELETE /v1/vault/vaults/{id}/members/{user_id}`
    #[inline]
    pub fn remove_member(&self, id: &str, user_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vault/vaults/{id}/members/{user_id}",
            &[&id, &user_id],
        )
    }

    /// `DELETE /v1/vault/vaults/{id}/authorizations/{tool}/{consumer_id}` - retira
    /// a autorização de um consumidor.
    ///
    /// Ferramenta fora de `flow`, `hooks`, `mailer`, `fiscal`, `etl` e `iam` é `422`, sem tocar
    /// o serviço.
    ///
    /// - `id`: ID do cofre (Snowflake)
    /// - `tool`: flow, hooks, mailer, fiscal, etl ou iam
    /// - `consumer_id`: ID do consumidor, ou * para todos da ferramenta
    ///
    /// Rota: `DELETE /v1/vault/vaults/{id}/authorizations/{tool}/{consumer_id}`
    #[inline]
    pub fn revoke(&self, id: &str, tool: &str, consumer_id: &str) -> Call<()> {
        Call::empty(
            &self.0,
            Method::DELETE,
            "/v1/vault/vaults/{id}/authorizations/{tool}/{consumer_id}",
            &[&id, &tool, &consumer_id],
        )
    }

    /// `PUT /v1/vault/vaults/{id}/members/{user_id}` - põe ou troca o papel de uma
    /// pessoa no cofre.
    ///
    /// Papéis: `reader`, `user` e `admin`. Exige papel `admin`, e a troca que
    /// deixaria o cofre sem nenhum admin é recusada com 412 `last_admin`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    /// - `user_id`: ID do usuario (Snowflake)
    ///
    /// Rota: `PUT /v1/vault/vaults/{id}/members/{user_id}`
    #[inline]
    pub fn set_member(
        &self,
        id: &str,
        user_id: &str,
        body: &VaultMemberSetBody,
    ) -> Call<VaultMember> {
        let mut call = Call::json(
            &self.0,
            Method::PUT,
            "/v1/vault/vaults/{id}/members/{user_id}",
            &[&id, &user_id],
        );
        call.set_json(body);
        call
    }
}

/// Rotas de `vault.values`. Acesso: `fz.vault().values()`.
#[derive(Debug, Clone)]
pub struct Values(pub(crate) Ferrazio);

impl Values {
    /// `POST /v1/vault/vaults/{id}/values` - guarda uma variável ou um segredo.
    ///
    /// Exige papel `admin` e cofre de valores (cofre de
    /// arquivos dá 412).
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `POST /v1/vault/vaults/{id}/values`
    #[inline]
    pub fn create_value(&self, id: &str, body: &VaultValueCreateBody) -> Call<VaultValue> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vault/vaults/{id}/values",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `DELETE /v1/vault/values/{id}` - apaga um valor.
    ///
    /// Vale para variável e segredo. Exige papel `admin` no cofre.
    ///
    /// - `id`: ID do valor (Snowflake)
    ///
    /// Rota: `DELETE /v1/vault/values/{id}`
    #[inline]
    pub fn delete_value(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vault/values/{id}", &[&id])
    }

    /// `POST /v1/vault/values/{id}/rotate` - troca o valor de um segredo (só
    /// fechado).
    ///
    /// Grava uma versão nova do segredo; quem usa passa a receber o valor novo. A
    /// resposta traz `value` vazio. Variável dá 412: troque pelo PATCH. Exige papel
    /// `admin`. Com `expected_version` (a versão lida), repetir a mesma rotação dá
    /// 409 `concurrent_rotation` em vez de empilhar outra versão.
    ///
    /// - `id`: ID do valor (Snowflake)
    ///
    /// Rota: `POST /v1/vault/values/{id}/rotate`
    #[inline]
    pub fn rotate_secret(&self, id: &str, body: &VaultValueRotateBody) -> Call<VaultValue> {
        let mut call = Call::json(
            &self.0,
            Method::POST,
            "/v1/vault/values/{id}/rotate",
            &[&id],
        );
        call.set_json(body);
        call
    }

    /// `POST /v1/vault/values/{id}/seal` - fecha uma variável. Irreversível.
    ///
    /// Fechado nunca volta a aberto: para abrir, apague e crie de novo.
    /// Exige papel `admin`.
    ///
    /// - `id`: ID do valor (Snowflake)
    ///
    /// Rota: `POST /v1/vault/values/{id}/seal`
    #[inline]
    pub fn seal_value(&self, id: &str) -> Call<VaultValue> {
        Call::json(&self.0, Method::POST, "/v1/vault/values/{id}/seal", &[&id])
    }

    /// `PATCH /v1/vault/values/{id}` - troca o valor de uma variável (só aberto).
    ///
    /// Segredo não se edita por aqui: o valor fechado só muda pela rotação, em
    /// `POST /v1/vault/values/{id}/rotate`. Exige papel `admin`. Com
    /// `expected_updated_at`, a troca só grava se ninguém mexeu depois da leitura.
    ///
    /// - `id`: ID do valor (Snowflake)
    ///
    /// Rota: `PATCH /v1/vault/values/{id}`
    #[inline]
    pub fn update_variable(&self, id: &str, body: &VaultValueSetBody) -> Call<VaultValue> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/vault/values/{id}", &[&id]);
        call.set_json(body);
        call
    }
}

/// Rotas de `vault.vaults`. Acesso: `fz.vault().vaults()`.
#[derive(Debug, Clone)]
pub struct Vaults(pub(crate) Ferrazio);

impl Vaults {
    /// `POST /v1/vault/vaults` - cria um cofre.
    ///
    /// `scope = tenant` pede `vault.tenant.manage` além do `vault.manage` da
    /// tabela de rotas: sem ela é `403` antes de tocar o serviço.
    ///
    /// Rota: `POST /v1/vault/vaults`
    #[inline]
    pub fn create_vault(&self, body: &VaultCreateBody) -> Call<VaultSummary> {
        let mut call = Call::json(&self.0, Method::POST, "/v1/vault/vaults", &[]);
        call.set_json(body);
        call
    }

    /// `DELETE /v1/vault/vaults/{id}` - apaga um cofre sem consumidor ligado.
    ///
    /// Exige papel `admin` no cofre. Se alguma ferramenta (fluxo, webhook, e-mail,
    /// fiscal) ainda usa o cofre, a resposta é 412 `vault_in_use`: o cofre existe,
    /// falta a condição (desligue o uso antes).
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `DELETE /v1/vault/vaults/{id}`
    #[inline]
    pub fn delete_vault(&self, id: &str) -> Call<()> {
        Call::empty(&self.0, Method::DELETE, "/v1/vault/vaults/{id}", &[&id])
    }

    /// `GET /v1/vault/vaults/{id}` - abre um cofre.
    ///
    /// No valor fechado, `value` vem sempre vazio: o segredo não sai pela API.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `GET /v1/vault/vaults/{id}`
    #[inline]
    pub fn get_vault(&self, id: &str) -> Call<VaultDetail> {
        Call::json(&self.0, Method::GET, "/v1/vault/vaults/{id}", &[&id])
    }

    /// `GET /v1/vault/vaults` - os cofres que quem pede enxerga (keyset).
    ///
    /// Cofre que a pessoa não vê não aparece: ser dono do tenant não abre o cofre
    /// de outra pessoa.
    ///
    /// Rota: `GET /v1/vault/vaults`
    #[inline]
    pub fn list_vaults(&self) -> ops::VaultsListVaults {
        ops::VaultsListVaults(Call::json(&self.0, Method::GET, "/v1/vault/vaults", &[]))
    }

    /// `PATCH /v1/vault/vaults/{id}` - troca nome, descrição e público.
    ///
    /// Exige papel `admin` no cofre. Campo ausente fica como está (descrição vazia
    /// apaga). O nome continua único no escopo. Com `expected_updated_at` (o
    /// `updated_at` lido), duas edições da mesma leitura não se apagam: a que
    /// chega depois dá 409 `concurrent_update`.
    ///
    /// - `id`: ID do cofre (Snowflake)
    ///
    /// Rota: `PATCH /v1/vault/vaults/{id}`
    #[inline]
    pub fn update_vault(&self, id: &str, body: &VaultUpdateBody) -> Call<VaultSummary> {
        let mut call = Call::json(&self.0, Method::PATCH, "/v1/vault/vaults/{id}", &[&id]);
        call.set_json(body);
        call
    }
}
