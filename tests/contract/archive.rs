// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::archive::AccessBody>("AccessBody");
    t.shape::<ferrazio::archive::ArchiveFileStatus>("ArchiveFileStatus");
    t.shape::<ferrazio::archive::ArchiveGrantSubject>("ArchiveGrantSubject");
    t.shape::<ferrazio::archive::ArchivePermission>("ArchivePermission");
    t.shape::<ferrazio::archive::ArchivePurgeReason>("ArchivePurgeReason");
    t.shape::<ferrazio::archive::ArchiveReviewDecision>("ArchiveReviewDecision");
    t.shape::<ferrazio::archive::ArchiveReviewDecisionInput>("ArchiveReviewDecisionInput");
    t.shape::<ferrazio::archive::ArchiveScanVerdict>("ArchiveScanVerdict");
    t.shape::<ferrazio::archive::ArchiveScope>("ArchiveScope");
    t.shape::<ferrazio::archive::ArchiveScopeInput>("ArchiveScopeInput");
    t.shape::<ferrazio::archive::ArchiveShareLinkKind>("ArchiveShareLinkKind");
    t.shape::<ferrazio::archive::ArchiveVaultStatus>("ArchiveVaultStatus");
    t.shape::<ferrazio::archive::ArchiveVisibility>("ArchiveVisibility");
    t.shape::<ferrazio::archive::ArchiveVisibilityInput>("ArchiveVisibilityInput");
    t.shape::<ferrazio::archive::CategoryUsageDto>("CategoryUsageDto");
    t.shape::<ferrazio::archive::ChunkedUploadDto>("ChunkedUploadDto");
    t.shape::<ferrazio::archive::ChunkedUploadStatus>("ChunkedUploadStatus");
    t.shape::<ferrazio::archive::CreateFolderBody>("CreateFolderBody");
    t.shape::<ferrazio::archive::DeleteFolderDto>("DeleteFolderDto");
    t.shape::<ferrazio::archive::FileDto>("FileDto");
    t.shape::<ferrazio::archive::FilePurgeDto>("FilePurgeDto");
    t.shape::<ferrazio::archive::FilePurgesListDto>("FilePurgesListDto");
    t.shape::<ferrazio::archive::FilesListDto>("FilesListDto");
    t.shape::<ferrazio::archive::FolderDto>("FolderDto");
    t.shape::<ferrazio::archive::FoldersListDto>("FoldersListDto");
    t.shape::<ferrazio::archive::GrantBody>("GrantBody");
    t.shape::<ferrazio::archive::GrantDto>("GrantDto");
    t.shape::<ferrazio::archive::GrantSubjectInput>("GrantSubjectInput");
    t.shape::<ferrazio::archive::GrantsListDto>("GrantsListDto");
    t.shape::<ferrazio::archive::MoveFileBody>("MoveFileBody");
    t.shape::<ferrazio::archive::QuarantineReviewDto>("QuarantineReviewDto");
    t.shape::<ferrazio::archive::QuarantineReviewsListDto>("QuarantineReviewsListDto");
    t.shape::<ferrazio::archive::RenameFolderBody>("RenameFolderBody");
    t.shape::<ferrazio::archive::ReviewQuarantineBody>("ReviewQuarantineBody");
    t.shape::<ferrazio::archive::ShareLinkBody>("ShareLinkBody");
    t.shape::<ferrazio::archive::ShareLinkDto>("ShareLinkDto");
    t.shape::<ferrazio::archive::ShareLinkKindInput>("ShareLinkKindInput");
    t.shape::<ferrazio::archive::ShareLinksListDto>("ShareLinksListDto");
    t.shape::<ferrazio::archive::StartChunkedUploadBody>("StartChunkedUploadBody");
    t.shape::<ferrazio::archive::StoragePoliciesDto>("StoragePoliciesDto");
    t.shape::<ferrazio::archive::StoragePolicyBody>("StoragePolicyBody");
    t.shape::<ferrazio::archive::StoragePolicyChangeDto>("StoragePolicyChangeDto");
    t.shape::<ferrazio::archive::StoragePolicyDto>("StoragePolicyDto");
    t.shape::<ferrazio::archive::StoragePolicyValuesDto>("StoragePolicyValuesDto");
    t.shape::<ferrazio::archive::StoragePolicyWriteDto>("StoragePolicyWriteDto");
    t.shape::<ferrazio::archive::UsageByCategoryDto>("UsageByCategoryDto");
    t.shape::<ferrazio::archive::VaultDto>("VaultDto");
    t.shape::<ferrazio::archive::VaultFilesUsageDto>("VaultFilesUsageDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/archive/uploads/{id}",
        "/v1/archive/uploads/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().abort("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/files/{id}/grants",
        "/v1/archive/files/s%201/grants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .add_grant("s 1", &harness::sample("GrantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/uploads/{id}/complete",
        "/v1/archive/uploads/s%201/complete",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().complete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/folders",
        "/v1/archive/folders",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .create_folder(&harness::sample("CreateFolderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/files/{id}/share-links",
        "/v1/archive/files/s%201/share-links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .create_share_link("s 1", &harness::sample("ShareLinkBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/archive/files/{id}",
        "/v1/archive/files/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().delete_file("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/archive/folders/{id}",
        "/v1/archive/folders/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().delete_folder("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/{id}",
        "/v1/archive/files/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().download("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/{id}/blocked-content",
        "/v1/archive/files/s%201/blocked-content",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().download_blocked("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/archive/files/{id}/force",
        "/v1/archive/files/s%201/force",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().force_delete_file("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/{id}/meta",
        "/v1/archive/files/s%201/meta",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().get_file_meta("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/policies",
        "/v1/archive/policies",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().get_policies().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/uploads/{id}",
        "/v1/archive/uploads/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().get_upload("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/usage",
        "/v1/archive/usage",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().get_usage().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/vault",
        "/v1/archive/vault",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().get_vault().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/vault-files/usage",
        "/v1/archive/vault-files/usage",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().get_vault_files_usage().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files",
        "/v1/archive/files",
        &[
            "organization_id=s 1",
            "page_size=7",
            "page_token=s 1",
            "folder_id=s 1",
            "q=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list()
                    .organization_id("s 1")
                    .page_size(7)
                    .page_token("s 1")
                    .folder_id("s 1")
                    .q("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/blocked",
        "/v1/archive/files/blocked",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_blocked()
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
        "GET",
        "/v1/archive/files/trash",
        "/v1/archive/files/trash",
        &["page_size=7", "page_token=s 1", "q=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_deleted()
                    .page_size(7)
                    .page_token("s 1")
                    .q("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/folders",
        "/v1/archive/folders",
        &["parent_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_folders()
                    .parent_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/{id}/grants",
        "/v1/archive/files/s%201/grants",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().list_grants("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/managed",
        "/v1/archive/files/managed",
        &["page_size=7", "page_token=s 1", "q=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_managed()
                    .page_size(7)
                    .page_token("s 1")
                    .q("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/trash/purges",
        "/v1/archive/files/trash/purges",
        &["page_size=7", "page_token=s 1", "q=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_purges()
                    .page_size(7)
                    .page_token("s 1")
                    .q("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/quarantine",
        "/v1/archive/quarantine",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_quarantined()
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
        "GET",
        "/v1/archive/quarantine/{id}/reviews",
        "/v1/archive/quarantine/s%201/reviews",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_quarantine_reviews("s 1")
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
        "GET",
        "/v1/archive/files/recent",
        "/v1/archive/files/recent",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_recent()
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
        "GET",
        "/v1/archive/files/shared",
        "/v1/archive/files/shared",
        &["page_size=7", "page_token=s 1", "q=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .list_shared()
                    .page_size(7)
                    .page_token("s 1")
                    .q("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/files/{id}/share-links",
        "/v1/archive/files/s%201/share-links",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().list_share_links("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/files/{id}/move",
        "/v1/archive/files/s%201/move",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .move_file("s 1", &harness::sample("MoveFileBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/archive/files/{id}/purge",
        "/v1/archive/files/s%201/purge",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().purge_file("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/archive/uploads/{id}/parts/{index}",
        "/v1/archive/uploads/s%201/parts/7",
        &["sha256=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .put_part("s 1", 7, "abc", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/archive/files/{id}/grants/{grant_id}",
        "/v1/archive/files/s%201/grants/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .remove_grant("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/archive/folders/{id}",
        "/v1/archive/folders/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .rename_folder("s 1", &harness::sample("RenameFolderBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/files/{id}/thaw-request",
        "/v1/archive/files/s%201/thaw-request",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().request_file_thaw("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/public/{token}",
        "/v1/archive/public/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().resolve_public("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/archive/public/{token}/raw",
        "/v1/archive/public/s%201/raw",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .resolve_public_raw("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/files/{id}/restore",
        "/v1/archive/files/s%201/restore",
        &[],
        &[],
        |fz| Box::pin(async move { fz.archive().restore_file("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/quarantine/{id}/review",
        "/v1/archive/quarantine/s%201/review",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .review_quarantine("s 1", &harness::sample("ReviewQuarantineBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/archive/files/{id}/share-links/{link_id}",
        "/v1/archive/files/s%201/share-links/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .revoke_share_link("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/archive/files/{id}/access",
        "/v1/archive/files/s%201/access",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .set_access("s 1", &harness::sample("AccessBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_1() {
    let mut t = Contract::calls().await;
    t.call(
        "PUT",
        "/v1/archive/policies",
        "/v1/archive/policies",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .set_policy(&harness::sample("StoragePolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/uploads",
        "/v1/archive/uploads",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .start(&harness::sample("StartChunkedUploadBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/archive/files",
        "/v1/archive/files",
        &[
            "name=s 1",
            "visibility=s 1",
            "scope=s 1",
            "organization_id=s 1",
            "managed=true",
            "managed_kind=s 1",
            "managed_ref_id=7",
            "folder_id=s 1",
        ],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.archive()
                    .upload("abc", "s 1")
                    .visibility("s 1")
                    .scope("s 1")
                    .organization_id("s 1")
                    .managed(true)
                    .managed_kind("s 1")
                    .managed_ref_id(7)
                    .folder_id("s 1")
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
