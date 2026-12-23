// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::vault::VaultAudience>("VaultAudience");
    t.shape::<ferrazio::vault::VaultAuthorization>("VaultAuthorization");
    t.shape::<ferrazio::vault::VaultAuthorizeBody>("VaultAuthorizeBody");
    t.shape::<ferrazio::vault::VaultCertificate>("VaultCertificate");
    t.shape::<ferrazio::vault::VaultCreateBody>("VaultCreateBody");
    t.shape::<ferrazio::vault::VaultDetail>("VaultDetail");
    t.shape::<ferrazio::vault::VaultFile>("VaultFile");
    t.shape::<ferrazio::vault::VaultFileCheck>("VaultFileCheck");
    t.shape::<ferrazio::vault::VaultFileCheckBody>("VaultFileCheckBody");
    t.shape::<ferrazio::vault::VaultFileDetected>("VaultFileDetected");
    t.shape::<ferrazio::vault::VaultFileReplaceBody>("VaultFileReplaceBody");
    t.shape::<ferrazio::vault::VaultFileType>("VaultFileType");
    t.shape::<ferrazio::vault::VaultFileUploadBody>("VaultFileUploadBody");
    t.shape::<ferrazio::vault::VaultFilesPage>("VaultFilesPage");
    t.shape::<ferrazio::vault::VaultKeyInfo>("VaultKeyInfo");
    t.shape::<ferrazio::vault::VaultKind>("VaultKind");
    t.shape::<ferrazio::vault::VaultMember>("VaultMember");
    t.shape::<ferrazio::vault::VaultMemberSetBody>("VaultMemberSetBody");
    t.shape::<ferrazio::vault::VaultRole>("VaultRole");
    t.shape::<ferrazio::vault::VaultScope>("VaultScope");
    t.shape::<ferrazio::vault::VaultSummary>("VaultSummary");
    t.shape::<ferrazio::vault::VaultTool>("VaultTool");
    t.shape::<ferrazio::vault::VaultUpdateBody>("VaultUpdateBody");
    t.shape::<ferrazio::vault::VaultUsedBy>("VaultUsedBy");
    t.shape::<ferrazio::vault::VaultValue>("VaultValue");
    t.shape::<ferrazio::vault::VaultValueCreateBody>("VaultValueCreateBody");
    t.shape::<ferrazio::vault::VaultValueKind>("VaultValueKind");
    t.shape::<ferrazio::vault::VaultValueRotateBody>("VaultValueRotateBody");
    t.shape::<ferrazio::vault::VaultValueSetBody>("VaultValueSetBody");
    t.shape::<ferrazio::vault::VaultsPage>("VaultsPage");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/vault/vaults/{id}/files/check",
        "/v1/vault/vaults/s%201/files/check",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .files()
                    .check_file("s 1", &harness::sample("VaultFileCheckBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vault/files/{id}",
        "/v1/vault/files/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vault().files().delete_file("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vault/files",
        "/v1/vault/files",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .files()
                    .list_files()
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vault/files/{id}",
        "/v1/vault/files/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .files()
                    .replace_file("s 1", &harness::sample("VaultFileReplaceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vault/vaults/{id}/files",
        "/v1/vault/vaults/s%201/files",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .files()
                    .upload_file("s 1", &harness::sample("VaultFileUploadBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vault/vaults/{id}/authorizations",
        "/v1/vault/vaults/s%201/authorizations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .members()
                    .authorize("s 1", &harness::sample("VaultAuthorizeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vault/vaults/{id}/members/{user_id}",
        "/v1/vault/vaults/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .members()
                    .remove_member("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vault/vaults/{id}/authorizations/{tool}/{consumer_id}",
        "/v1/vault/vaults/s%201/authorizations/s%201/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .members()
                    .revoke("s 1", "s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/vault/vaults/{id}/members/{user_id}",
        "/v1/vault/vaults/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .members()
                    .set_member("s 1", "s 1", &harness::sample("VaultMemberSetBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vault/vaults/{id}/values",
        "/v1/vault/vaults/s%201/values",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .values()
                    .create_value("s 1", &harness::sample("VaultValueCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vault/values/{id}",
        "/v1/vault/values/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .values()
                    .delete_value("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vault/values/{id}/rotate",
        "/v1/vault/values/s%201/rotate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .values()
                    .rotate_secret("s 1", &harness::sample("VaultValueRotateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vault/values/{id}/seal",
        "/v1/vault/values/s%201/seal",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vault().values().seal_value("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PATCH",
        "/v1/vault/values/{id}",
        "/v1/vault/values/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .values()
                    .update_variable("s 1", &harness::sample("VaultValueSetBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/vault/vaults",
        "/v1/vault/vaults",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .vaults()
                    .create_vault(&harness::sample("VaultCreateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/vault/vaults/{id}",
        "/v1/vault/vaults/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .vaults()
                    .delete_vault("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/vault/vaults/{id}",
        "/v1/vault/vaults/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.vault().vaults().get_vault("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/vault/vaults",
        "/v1/vault/vaults",
        &["kind=secrets", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .vaults()
                    .list_vaults()
                    .kind(ferrazio::vault::VaultKind::from("secrets"))
                    .page_size(7)
                    .page_token("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/vault/vaults/{id}",
        "/v1/vault/vaults/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.vault()
                    .vaults()
                    .update_vault("s 1", &harness::sample("VaultUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
