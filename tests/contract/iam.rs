// Gerado por scripts/generate.ts. Não edite.

use crate::harness::{self, Contract};

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::iam::AccountantInviteBody>("AccountantInviteBody");
    t.shape::<ferrazio::iam::AccountantInvitedDto>("AccountantInvitedDto");
    t.shape::<ferrazio::iam::AccountantLinkDto>("AccountantLinkDto");
    t.shape::<ferrazio::iam::AccountantLinkPageDto>("AccountantLinkPageDto");
    t.shape::<ferrazio::iam::AddMemberBody>("AddMemberBody");
    t.shape::<ferrazio::iam::AddressAddBody>("AddressAddBody");
    t.shape::<ferrazio::iam::AddressUpdateBody>("AddressUpdateBody");
    t.shape::<ferrazio::iam::ApiKeyCreatedDto>("ApiKeyCreatedDto");
    t.shape::<ferrazio::iam::ApiKeyDto>("ApiKeyDto");
    t.shape::<ferrazio::iam::ApiKeyListDto>("ApiKeyListDto");
    t.shape::<ferrazio::iam::ApiKeyModeDto>("ApiKeyModeDto");
    t.shape::<ferrazio::iam::ApiKeyOrganizationScopeDto>("ApiKeyOrganizationScopeDto");
    t.shape::<ferrazio::iam::ApiKeySessionDto>("ApiKeySessionDto");
    t.shape::<ferrazio::iam::AppClientCreatedDto>("AppClientCreatedDto");
    t.shape::<ferrazio::iam::AppClientDisabledDto>("AppClientDisabledDto");
    t.shape::<ferrazio::iam::AppClientDto>("AppClientDto");
    t.shape::<ferrazio::iam::AppClientIssuedSecretDto>("AppClientIssuedSecretDto");
    t.shape::<ferrazio::iam::AppClientListDto>("AppClientListDto");
    t.shape::<ferrazio::iam::AppClientSecretDto>("AppClientSecretDto");
    t.shape::<ferrazio::iam::AppDeviceDto>("AppDeviceDto");
    t.shape::<ferrazio::iam::AppDeviceListDto>("AppDeviceListDto");
    t.shape::<ferrazio::iam::AppInstallationDto>("AppInstallationDto");
    t.shape::<ferrazio::iam::AppInstallationListDto>("AppInstallationListDto");
    t.shape::<ferrazio::iam::AppInstallationStatus>("AppInstallationStatus");
    t.shape::<ferrazio::iam::AppScopeDto>("AppScopeDto");
    t.shape::<ferrazio::iam::AppUninstallDto>("AppUninstallDto");
    t.shape::<ferrazio::iam::AuthorizeApproveBody>("AuthorizeApproveBody");
    t.shape::<ferrazio::iam::AuthorizeDenyBody>("AuthorizeDenyBody");
    t.shape::<ferrazio::iam::AuthorizePreviewDto>("AuthorizePreviewDto");
    t.shape::<ferrazio::iam::AuthorizeRedirectDto>("AuthorizeRedirectDto");
    t.shape::<ferrazio::iam::BearerTokenType>("BearerTokenType");
    t.shape::<ferrazio::iam::BillingContactBody>("BillingContactBody");
    t.shape::<ferrazio::iam::BillingContactSource>("BillingContactSource");
    t.shape::<ferrazio::iam::CacheGrantDto>("CacheGrantDto");
    t.shape::<ferrazio::iam::CachePolicyDto>("CachePolicyDto");
    t.shape::<ferrazio::iam::CashOperatorDto>("CashOperatorDto");
    t.shape::<ferrazio::iam::CompanyLookup>("CompanyLookup");
    t.shape::<ferrazio::iam::CompanyLookupPartner>("CompanyLookupPartner");
    t.shape::<ferrazio::iam::CompanyPartnerKind>("CompanyPartnerKind");
    t.shape::<ferrazio::iam::CreateApiKeyBody>("CreateApiKeyBody");
    t.shape::<ferrazio::iam::CreateAppClientBody>("CreateAppClientBody");
    t.shape::<ferrazio::iam::CreateGroupBody>("CreateGroupBody");
    t.shape::<ferrazio::iam::CreateIamThemeBody>("CreateIamThemeBody");
    t.shape::<ferrazio::iam::CreateOrganizationBody>("CreateOrganizationBody");
    t.shape::<ferrazio::iam::CreateOrganizationUnitBody>("CreateOrganizationUnitBody");
    t.shape::<ferrazio::iam::CreatePublishableKeyBody>("CreatePublishableKeyBody");
    t.shape::<ferrazio::iam::CreateRoleBody>("CreateRoleBody");
    t.shape::<ferrazio::iam::DuplicateIamThemeBody>("DuplicateIamThemeBody");
    t.shape::<ferrazio::iam::EligibleOrganizationDto>("EligibleOrganizationDto");
    t.shape::<ferrazio::iam::EmailAddBody>("EmailAddBody");
    t.shape::<ferrazio::iam::EmailSuggestionDto>("EmailSuggestionDto");
    t.shape::<ferrazio::iam::EmailSuggestionListDto>("EmailSuggestionListDto");
    t.shape::<ferrazio::iam::EmailUpdateBody>("EmailUpdateBody");
    t.shape::<ferrazio::iam::GrantPermissionBody>("GrantPermissionBody");
    t.shape::<ferrazio::iam::IamAccessGrantDto>("IamAccessGrantDto");
    t.shape::<ferrazio::iam::IamAccessSourceDto>("IamAccessSourceDto");
    t.shape::<ferrazio::iam::IamAccessSourceKind>("IamAccessSourceKind");
    t.shape::<ferrazio::iam::IamAccountantLinkStatus>("IamAccountantLinkStatus");
    t.shape::<ferrazio::iam::IamActiveThemeDto>("IamActiveThemeDto");
    t.shape::<ferrazio::iam::IamAddressType>("IamAddressType");
    t.shape::<ferrazio::iam::IamAddressTypeOrUnspecified>("IamAddressTypeOrUnspecified");
    t.shape::<ferrazio::iam::IamBankAccountType>("IamBankAccountType");
    t.shape::<ferrazio::iam::IamCompanyType>("IamCompanyType");
    t.shape::<ferrazio::iam::IamCompanyTypeOrUnspecified>("IamCompanyTypeOrUnspecified");
    t.shape::<ferrazio::iam::IamDomainCertStatus>("IamDomainCertStatus");
    t.shape::<ferrazio::iam::IamDomainCheckOutcome>("IamDomainCheckOutcome");
    t.shape::<ferrazio::iam::IamDomainDto>("IamDomainDto");
    t.shape::<ferrazio::iam::IamDomainListDto>("IamDomainListDto");
    t.shape::<ferrazio::iam::IamDomainPurpose>("IamDomainPurpose");
    t.shape::<ferrazio::iam::IamDomainRevokeReason>("IamDomainRevokeReason");
    t.shape::<ferrazio::iam::IamDomainVerifyDto>("IamDomainVerifyDto");
    t.shape::<ferrazio::iam::IamDuplicateMatchKind>("IamDuplicateMatchKind");
    t.shape::<ferrazio::iam::IamEffectivePermissionDto>("IamEffectivePermissionDto");
    t.shape::<ferrazio::iam::IamEffectivePermissionListDto>("IamEffectivePermissionListDto");
    t.shape::<ferrazio::iam::IamFiscalPeriodPolicyDto>("IamFiscalPeriodPolicyDto");
    t.shape::<ferrazio::iam::IamGroupKind>("IamGroupKind");
    t.shape::<ferrazio::iam::IamGroupMemberDto>("IamGroupMemberDto");
    t.shape::<ferrazio::iam::IamGroupMemberPageDto>("IamGroupMemberPageDto");
    t.shape::<ferrazio::iam::IamGroupPageDto>("IamGroupPageDto");
    t.shape::<ferrazio::iam::IamGroupSummaryDto>("IamGroupSummaryDto");
    t.shape::<ferrazio::iam::IamIdpDto>("IamIdpDto");
    t.shape::<ferrazio::iam::IamIdpListDto>("IamIdpListDto");
    t.shape::<ferrazio::iam::IamLoginState>("IamLoginState");
    t.shape::<ferrazio::iam::IamMaritalStatus>("IamMaritalStatus");
    t.shape::<ferrazio::iam::IamMaritalStatusOrUnspecified>("IamMaritalStatusOrUnspecified");
    t.shape::<ferrazio::iam::IamMemberAccessDto>("IamMemberAccessDto");
    t.shape::<ferrazio::iam::IamMemberDetailDto>("IamMemberDetailDto");
    t.shape::<ferrazio::iam::IamMemberDetailListDto>("IamMemberDetailListDto");
    t.shape::<ferrazio::iam::IamMemberDto>("IamMemberDto");
    t.shape::<ferrazio::iam::IamMemberListDto>("IamMemberListDto");
    t.shape::<ferrazio::iam::IamMemberRoleDto>("IamMemberRoleDto");
    t.shape::<ferrazio::iam::IamMemberRoleListDto>("IamMemberRoleListDto");
    t.shape::<ferrazio::iam::IamMemberRoleRefDto>("IamMemberRoleRefDto");
    t.shape::<ferrazio::iam::IamMemberUnitDto>("IamMemberUnitDto");
    t.shape::<ferrazio::iam::IamMemberUnitListDto>("IamMemberUnitListDto");
    t.shape::<ferrazio::iam::IamMembershipStatus>("IamMembershipStatus");
    t.shape::<ferrazio::iam::IamMyMembershipDto>("IamMyMembershipDto");
    t.shape::<ferrazio::iam::IamMyMembershipStatus>("IamMyMembershipStatus");
    t.shape::<ferrazio::iam::IamOrgAccessStatus>("IamOrgAccessStatus");
    t.shape::<ferrazio::iam::IamOrgBillingStatus>("IamOrgBillingStatus");
    t.shape::<ferrazio::iam::IamOrgKind>("IamOrgKind");
    t.shape::<ferrazio::iam::IamOrgStatus>("IamOrgStatus");
    t.shape::<ferrazio::iam::IamOrganizationAppearanceBody>("IamOrganizationAppearanceBody");
    t.shape::<ferrazio::iam::IamOrganizationAppearanceDto>("IamOrganizationAppearanceDto");
    t.shape::<ferrazio::iam::IamOrganizationListDto>("IamOrganizationListDto");
    t.shape::<ferrazio::iam::IamOrganizationSummaryDto>("IamOrganizationSummaryDto");
    t.shape::<ferrazio::iam::IamOrganizationUnitListDto>("IamOrganizationUnitListDto");
    t.shape::<ferrazio::iam::IamOrganizationUnitSummaryDto>("IamOrganizationUnitSummaryDto");
    t.shape::<ferrazio::iam::IamPermissionCatalogDto>("IamPermissionCatalogDto");
    t.shape::<ferrazio::iam::IamPermissionCatalogEntryDto>("IamPermissionCatalogEntryDto");
    t.shape::<ferrazio::iam::IamPermissionScope>("IamPermissionScope");
    t.shape::<ferrazio::iam::IamPersonSettingsScope>("IamPersonSettingsScope");
    t.shape::<ferrazio::iam::IamPersonType>("IamPersonType");
    t.shape::<ferrazio::iam::IamPersonTypeOrUnspecified>("IamPersonTypeOrUnspecified");
    t.shape::<ferrazio::iam::IamPhoneType>("IamPhoneType");
    t.shape::<ferrazio::iam::IamPhoneTypeOrUnspecified>("IamPhoneTypeOrUnspecified");
    t.shape::<ferrazio::iam::IamPixKeyType>("IamPixKeyType");
    t.shape::<ferrazio::iam::IamPixKeyTypeOrUnspecified>("IamPixKeyTypeOrUnspecified");
    t.shape::<ferrazio::iam::IamResolvedUserDto>("IamResolvedUserDto");
    t.shape::<ferrazio::iam::IamResolvedUserListDto>("IamResolvedUserListDto");
    t.shape::<ferrazio::iam::IamRoleDetailDto>("IamRoleDetailDto");
    t.shape::<ferrazio::iam::IamRoleDetailListDto>("IamRoleDetailListDto");
    t.shape::<ferrazio::iam::IamRoleListDto>("IamRoleListDto");
    t.shape::<ferrazio::iam::IamRolePermissionDto>("IamRolePermissionDto");
    t.shape::<ferrazio::iam::IamRolePermissionListDto>("IamRolePermissionListDto");
    t.shape::<ferrazio::iam::IamRoleSummaryDto>("IamRoleSummaryDto");
    t.shape::<ferrazio::iam::IamSsoPolicyDto>("IamSsoPolicyDto");
    t.shape::<ferrazio::iam::IamSubtreeDto>("IamSubtreeDto");
    t.shape::<ferrazio::iam::IamTeamPageDto>("IamTeamPageDto");
    t.shape::<ferrazio::iam::IamThemeContentBody>("IamThemeContentBody");
    t.shape::<ferrazio::iam::IamThemeDto>("IamThemeDto");
    t.shape::<ferrazio::iam::IamThemeVersionBody>("IamThemeVersionBody");
    t.shape::<ferrazio::iam::IamThemesDocumentDto>("IamThemesDocumentDto");
    t.shape::<ferrazio::iam::IdpBody>("IdpBody");
    t.shape::<ferrazio::iam::InviteBody>("InviteBody");
    t.shape::<ferrazio::iam::IssueApiKeySessionBody>("IssueApiKeySessionBody");
    t.shape::<ferrazio::iam::IssueCacheGrantBody>("IssueCacheGrantBody");
    t.shape::<ferrazio::iam::LocationCityDto>("LocationCityDto");
    t.shape::<ferrazio::iam::LocationCityListDto>("LocationCityListDto");
    t.shape::<ferrazio::iam::LocationPostalAddressDto>("LocationPostalAddressDto");
    t.shape::<ferrazio::iam::LocationStateDto>("LocationStateDto");
    t.shape::<ferrazio::iam::LocationStateListDto>("LocationStateListDto");
    t.shape::<ferrazio::iam::LoginDomainOnlyBody>("LoginDomainOnlyBody");
    t.shape::<ferrazio::iam::LoginDomainOnlyDto>("LoginDomainOnlyDto");
    t.shape::<ferrazio::iam::LoginInviteSentDto>("LoginInviteSentDto");
    t.shape::<ferrazio::iam::LoginPasswordResetSentDto>("LoginPasswordResetSentDto");
    t.shape::<ferrazio::iam::MemberCreateBody>("MemberCreateBody");
    t.shape::<ferrazio::iam::MemberResolveUsersBody>("MemberResolveUsersBody");
    t.shape::<ferrazio::iam::MemberRoleBody>("MemberRoleBody");
    t.shape::<ferrazio::iam::MemberStatusBody>("MemberStatusBody");
    t.shape::<ferrazio::iam::MemberUnitBody>("MemberUnitBody");
    t.shape::<ferrazio::iam::OAuthForm>("OAuthForm");
    t.shape::<ferrazio::iam::OAuthTokenDto>("OAuthTokenDto");
    t.shape::<ferrazio::iam::OAuthTokenType>("OAuthTokenType");
    t.shape::<ferrazio::iam::PartnerCheckVerificationDto>("PartnerCheckVerificationDto");
    t.shape::<ferrazio::iam::PartnerCreateOrganizationDto>("PartnerCreateOrganizationDto");
    t.shape::<ferrazio::iam::PartnerCreatedOrganizationDto>("PartnerCreatedOrganizationDto");
    t.shape::<ferrazio::iam::PartnerGrantModulesDto>("PartnerGrantModulesDto");
    t.shape::<ferrazio::iam::PartnerInstallationDto>("PartnerInstallationDto");
    t.shape::<ferrazio::iam::PartnerModuleDto>("PartnerModuleDto");
    t.shape::<ferrazio::iam::PartnerModuleStatus>("PartnerModuleStatus");
    t.shape::<ferrazio::iam::PartnerModulesDto>("PartnerModulesDto");
    t.shape::<ferrazio::iam::PartnerOrganizationDto>("PartnerOrganizationDto");
    t.shape::<ferrazio::iam::PartnerOwnerDto>("PartnerOwnerDto");
    t.shape::<ferrazio::iam::PartnerPreinstallDto>("PartnerPreinstallDto");
    t.shape::<ferrazio::iam::PartnerSendVerificationDto>("PartnerSendVerificationDto");
    t.shape::<ferrazio::iam::PartnerTermsDto>("PartnerTermsDto");
    t.shape::<ferrazio::iam::PartnerTokenDto>("PartnerTokenDto");
    t.shape::<ferrazio::iam::PartnerVerificationChannel>("PartnerVerificationChannel");
    t.shape::<ferrazio::iam::PartnerVerificationCheckedDto>("PartnerVerificationCheckedDto");
    t.shape::<ferrazio::iam::PartnerVerificationSentDto>("PartnerVerificationSentDto");
    t.shape::<ferrazio::iam::PersonAdditionalDataBody>("PersonAdditionalDataBody");
    t.shape::<ferrazio::iam::PersonAdditionalDataDto>("PersonAdditionalDataDto");
    t.shape::<ferrazio::iam::PersonAddressListDto>("PersonAddressListDto");
    t.shape::<ferrazio::iam::PersonAddressRecordDto>("PersonAddressRecordDto");
    t.shape::<ferrazio::iam::PersonAliasesDto>("PersonAliasesDto");
    t.shape::<ferrazio::iam::PersonBankAccount>("PersonBankAccount");
    t.shape::<ferrazio::iam::PersonBankAccountAddBody>("PersonBankAccountAddBody");
    t.shape::<ferrazio::iam::PersonBankAccountList>("PersonBankAccountList");
    t.shape::<ferrazio::iam::PersonBillingProfileDto>("PersonBillingProfileDto");
    t.shape::<ferrazio::iam::PersonCreateBody>("PersonCreateBody");
    t.shape::<ferrazio::iam::PersonDetailsDto>("PersonDetailsDto");
    t.shape::<ferrazio::iam::PersonDuplicateGroupDto>("PersonDuplicateGroupDto");
    t.shape::<ferrazio::iam::PersonDuplicateGroupPageDto>("PersonDuplicateGroupPageDto");
    t.shape::<ferrazio::iam::PersonEmailListDto>("PersonEmailListDto");
    t.shape::<ferrazio::iam::PersonEmailRecordDto>("PersonEmailRecordDto");
    t.shape::<ferrazio::iam::PersonIndividualBody>("PersonIndividualBody");
    t.shape::<ferrazio::iam::PersonIndividualDetailsDto>("PersonIndividualDetailsDto");
    t.shape::<ferrazio::iam::PersonLegalBody>("PersonLegalBody");
    t.shape::<ferrazio::iam::PersonLegalDetailsDto>("PersonLegalDetailsDto");
    t.shape::<ferrazio::iam::PersonLink>("PersonLink");
    t.shape::<ferrazio::iam::PersonLinkAddBody>("PersonLinkAddBody");
    t.shape::<ferrazio::iam::PersonLinkList>("PersonLinkList");
    t.shape::<ferrazio::iam::PersonLinkMemberType>("PersonLinkMemberType");
    t.shape::<ferrazio::iam::PersonLinkRole>("PersonLinkRole");
    t.shape::<ferrazio::iam::PersonLinkRoleBody>("PersonLinkRoleBody");
    t.shape::<ferrazio::iam::PersonLinkRoleKind>("PersonLinkRoleKind");
    t.shape::<ferrazio::iam::PersonLinkRoleList>("PersonLinkRoleList");
    t.shape::<ferrazio::iam::PersonLinkUpdateBody>("PersonLinkUpdateBody");
    t.shape::<ferrazio::iam::PersonLookupBody>("PersonLookupBody");
    t.shape::<ferrazio::iam::PersonMergeBody>("PersonMergeBody");
    t.shape::<ferrazio::iam::PersonMergeDto>("PersonMergeDto");
    t.shape::<ferrazio::iam::PersonPageDto>("PersonPageDto");
    t.shape::<ferrazio::iam::PersonPhoneListDto>("PersonPhoneListDto");
    t.shape::<ferrazio::iam::PersonPhoneRecordDto>("PersonPhoneRecordDto");
    t.shape::<ferrazio::iam::PersonPixKeyListDto>("PersonPixKeyListDto");
    t.shape::<ferrazio::iam::PersonPixKeyRecordDto>("PersonPixKeyRecordDto");
    t.shape::<ferrazio::iam::PersonSettingsDto>("PersonSettingsDto");
    t.shape::<ferrazio::iam::PersonSummaryDto>("PersonSummaryDto");
    t.shape::<ferrazio::iam::PersonTagsBody>("PersonTagsBody");
    t.shape::<ferrazio::iam::PersonUpdateBody>("PersonUpdateBody");
    t.shape::<ferrazio::iam::PhoneAddBody>("PhoneAddBody");
    t.shape::<ferrazio::iam::PhoneUpdateBody>("PhoneUpdateBody");
    t.shape::<ferrazio::iam::PixKeyAddBody>("PixKeyAddBody");
    t.shape::<ferrazio::iam::PublishableKeyDto>("PublishableKeyDto");
    t.shape::<ferrazio::iam::PublishableKeyListDto>("PublishableKeyListDto");
    t.shape::<ferrazio::iam::PublishableKeyModeDto>("PublishableKeyModeDto");
    t.shape::<ferrazio::iam::PublishableKeyOriginBody>("PublishableKeyOriginBody");
    t.shape::<ferrazio::iam::PutCachePolicyBody>("PutCachePolicyBody");
    t.shape::<ferrazio::iam::RegisterAppDeviceBody>("RegisterAppDeviceBody");
    t.shape::<ferrazio::iam::RegisterAppDeviceDto>("RegisterAppDeviceDto");
    t.shape::<ferrazio::iam::RegisterIamDomainBody>("RegisterIamDomainBody");
    t.shape::<ferrazio::iam::ResolvedBillingContactDto>("ResolvedBillingContactDto");
    t.shape::<ferrazio::iam::SetFiscalPeriodPolicyBody>("SetFiscalPeriodPolicyBody");
    t.shape::<ferrazio::iam::SetMyCashPinBody>("SetMyCashPinBody");
    t.shape::<ferrazio::iam::SetSettingsBody>("SetSettingsBody");
    t.shape::<ferrazio::iam::SsoPolicyBody>("SsoPolicyBody");
    t.shape::<ferrazio::iam::SupervisorCheckBody>("SupervisorCheckBody");
    t.shape::<ferrazio::iam::SupervisorCheckDto>("SupervisorCheckDto");
    t.shape::<ferrazio::iam::UpdateAppClientBody>("UpdateAppClientBody");
    t.shape::<ferrazio::iam::UpdateGroupBody>("UpdateGroupBody");
    t.shape::<ferrazio::iam::UpdateIamThemeBody>("UpdateIamThemeBody");
    t.shape::<ferrazio::iam::UpdateMemberCashOperatorBody>("UpdateMemberCashOperatorBody");
    t.shape::<ferrazio::iam::UpdateOrganizationBody>("UpdateOrganizationBody");
    t.shape::<ferrazio::iam::UpdateOrganizationUnitBody>("UpdateOrganizationUnitBody");
    t.shape::<ferrazio::iam::UpdateRoleBody>("UpdateRoleBody");
    t.shape::<ferrazio::iam::UserPreferenceDto>("UserPreferenceDto");
    t.shape::<ferrazio::iam::UserPreferencePutBody>("UserPreferencePutBody");
    t.shape::<ferrazio::iam::UserPreferencesDto>("UserPreferencesDto");
    t.shape::<ferrazio::iam::HookJwk>("HookJwk");
    t.shape::<ferrazio::iam::HookJwks>("HookJwks");
    t.shape::<ferrazio::iam::HooksSigningKeyRole>("HooksSigningKeyRole");
    t.shape::<ferrazio::iam::SheetImportBody>("SheetImportBody");
    t.shape::<ferrazio::iam::SheetImportKeyDto>("SheetImportKeyDto");
    t.shape::<ferrazio::iam::SheetImportRejectionDto>("SheetImportRejectionDto");
    t.shape::<ferrazio::iam::SheetImportReportDto>("SheetImportReportDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call(
        "POST",
        "/v1/iam/api-keys",
        "/v1/iam/api-keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .api_keys()
                    .create(&harness::sample("CreateApiKeyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/auth/api-key/token",
        "/v1/auth/api-key/token",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .api_keys()
                    .issue_session(&harness::sample("IssueApiKeySessionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/api-keys",
        "/v1/iam/api-keys",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().api_keys().list().send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/api-keys/{key_id}",
        "/v1/iam/api-keys/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().api_keys().revoke("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/cache-policy",
        "/v1/iam/cache-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .get_cache_policy()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/cache-grants",
        "/v1/iam/cache-grants",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .issue_cache_grant(&harness::sample("IssueCacheGrantBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/app-devices",
        "/v1/iam/app-devices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .list_app_devices()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/members/{member_id}/app-devices",
        "/v1/iam/members/s%201/app-devices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .list_member_app_devices("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/iam/cache-policy",
        "/v1/iam/cache-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .put_cache_policy(&harness::sample("PutCachePolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/app-devices",
        "/v1/iam/app-devices",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .register_app_device(&harness::sample("RegisterAppDeviceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/app-devices/{device_id}",
        "/v1/iam/app-devices/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .remove_app_device("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/members/{member_id}/app-devices/{device_id}",
        "/v1/iam/members/s%201/app-devices/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .app_devices()
                    .remove_member_app_device("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/themes/{id}/activate",
        "/v1/iam/themes/s%201/activate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .activate_theme("s 1", &harness::sample("IamThemeVersionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/themes/organization",
        "/v1/iam/themes/organization",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .clear_organization_appearance()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/iam/themes", "/v1/iam/themes", &[], &[], |fz| {
        Box::pin(async move {
            fz.iam()
                .appearance()
                .create_theme(&harness::sample("CreateIamThemeBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "POST",
        "/v1/iam/themes/deactivate",
        "/v1/iam/themes/deactivate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .deactivate_theme(&harness::sample("IamThemeVersionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/themes/{id}",
        "/v1/iam/themes/s%201",
        &["expected_version=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .delete_theme("s 1", 7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/themes/{id}/duplicate",
        "/v1/iam/themes/s%201/duplicate",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .duplicate_theme("s 1", &harness::sample("DuplicateIamThemeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/themes/active",
        "/v1/iam/themes/active",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .get_active_theme()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("GET", "/v1/iam/themes", "/v1/iam/themes", &[], &[], |fz| {
        Box::pin(async move { fz.iam().appearance().get_themes().send().await.map(drop) })
    })
    .await;
    t.call(
        "PUT",
        "/v1/iam/themes/organization",
        "/v1/iam/themes/organization",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .set_organization_appearance(&harness::sample("IamOrganizationAppearanceBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/iam/themes/{id}",
        "/v1/iam/themes/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .appearance()
                    .update_theme("s 1", &harness::sample("UpdateIamThemeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/oauth/authorize/approve",
        "/v1/oauth/authorize/approve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .authorize_approve(&harness::sample("AuthorizeApproveBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/oauth/authorize/deny",
        "/v1/oauth/authorize/deny",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .authorize_deny(&harness::sample("AuthorizeDenyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/oauth/authorize",
        "/v1/oauth/authorize",
        &[
            "response_type=s 1",
            "client_id=s 1",
            "redirect_uri=s 1",
            "code_challenge=s 1",
            "code_challenge_method=s 1",
            "scope=s 1",
            "state=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .authorize_preview("s 1", "s 1", "s 1", "s 1", "s 1")
                    .scope("s 1")
                    .state("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/apps/clients",
        "/v1/iam/apps/clients",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .create_client(&harness::sample("CreateAppClientBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/oauth/installation",
        "/v1/oauth/installation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .current_installation()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/apps/installations/{id}",
        "/v1/iam/apps/installations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .delete_installation("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/apps/clients/{client_id}/disable",
        "/v1/iam/apps/clients/s%201/disable",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().apps().disable_client("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/apps/clients/{client_id}",
        "/v1/iam/apps/clients/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().apps().get_client("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/apps/clients",
        "/v1/iam/apps/clients",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().apps().list_clients().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/apps/installations",
        "/v1/iam/apps/installations",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().apps().list_installations().send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/oauth/signing-keys",
        "/v1/oauth/signing-keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .list_oauth_signing_keys()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/oauth/revoke",
        "/v1/oauth/revoke",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .revoke(&harness::sample("OAuthForm"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/apps/clients/{client_id}/secrets",
        "/v1/iam/apps/clients/s%201/secrets",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .rotate_client_secret("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/oauth/token",
        "/v1/oauth/token",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .token(&harness::sample("OAuthForm"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/iam/apps/clients/{client_id}",
        "/v1/iam/apps/clients/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .apps()
                    .update_client("s 1", &harness::sample("UpdateAppClientBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/addresses",
        "/v1/persons/s%201/addresses",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_address("s 1", &harness::sample("AddressAddBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/bank-accounts",
        "/v1/persons/s%201/bank-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_bank_account("s 1", &harness::sample("PersonBankAccountAddBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/emails",
        "/v1/persons/s%201/emails",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_email("s 1", &harness::sample("EmailAddBody"))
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
        "POST",
        "/v1/persons/links",
        "/v1/persons/links",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_link(&harness::sample("PersonLinkAddBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/me/bank-accounts",
        "/v1/me/bank-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_my_bank_account(&harness::sample("PersonBankAccountAddBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/phones",
        "/v1/persons/s%201/phones",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_phone("s 1", &harness::sample("PhoneAddBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/pix-keys",
        "/v1/persons/s%201/pix-keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .add_pix_key("s 1", &harness::sample("PixKeyAddBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons",
        "/v1/persons",
        &[],
        &["idempotency-key"],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .create(&harness::sample("PersonCreateBody"))
                    .idempotency_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/link-roles",
        "/v1/persons/link-roles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .create_role(&harness::sample("PersonLinkRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/persons/{person_id}",
        "/v1/persons/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().cadastro().delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/persons/link-roles/{role_id}",
        "/v1/persons/link-roles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .delete_role("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/by-document",
        "/v1/persons/by-document",
        &["document=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .find_by_document("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/additional-data",
        "/v1/persons/s%201/additional-data",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .get_additional_data("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/billing-profile",
        "/v1/persons/s%201/billing-profile",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .get_billing_profile("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/details",
        "/v1/persons/s%201/details",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .get_details("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/individual-details",
        "/v1/persons/s%201/individual-details",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .get_individual("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/legal-details",
        "/v1/persons/s%201/legal-details",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().cadastro().get_legal("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}",
        "/v1/persons/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().cadastro().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/settings",
        "/v1/persons/settings",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .get_settings()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/import",
        "/v1/persons/import",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .import(&harness::sample("SheetImportBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/addresses",
        "/v1/persons/s%201/addresses",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_addresses("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/bank-accounts",
        "/v1/persons/s%201/bank-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_bank_accounts("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/duplicates",
        "/v1/persons/duplicates",
        &["page_token=s 1", "page_size=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_duplicates()
                    .page_token("s 1")
                    .page_size(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/emails",
        "/v1/persons/s%201/emails",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_emails("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/links",
        "/v1/persons/s%201/links",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().cadastro().list_links("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/merges",
        "/v1/persons/s%201/merges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_merges("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/bank-accounts",
        "/v1/me/bank-accounts",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_my_bank_accounts()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons",
        "/v1/persons",
        &[
            "person_type=s 1",
            "page_token=s 1",
            "page_size=7",
            "q=s 1",
            "tag=s 1",
        ],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_persons()
                    .person_type("s 1")
                    .page_token("s 1")
                    .page_size(7)
                    .q("s 1")
                    .tag("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/phones",
        "/v1/persons/s%201/phones",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_phones("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/{person_id}/pix-keys",
        "/v1/persons/s%201/pix-keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .list_pix_keys("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/link-roles",
        "/v1/persons/link-roles",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().cadastro().list_roles().send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/lookup",
        "/v1/persons/lookup",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .lookup_by_document(&harness::sample("PersonLookupBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/company-lookup/{cnpj}",
        "/v1/persons/company-lookup/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .lookup_company("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/merges",
        "/v1/persons/s%201/merges",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .merge("s 1", &harness::sample("PersonMergeBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/addresses/{address_id}",
        "/v1/addresses/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_address("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/persons/{person_id}/bank-accounts/{bank_account_id}",
        "/v1/persons/s%201/bank-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_bank_account("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/emails/{email_id}",
        "/v1/emails/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_email("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/persons/links/{link_id}",
        "/v1/persons/links/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_link("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/me/bank-accounts/{bank_account_id}",
        "/v1/me/bank-accounts/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_my_bank_account("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/phones/{phone_id}",
        "/v1/phones/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_phone("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/pix-keys/{pix_key_id}",
        "/v1/pix-keys/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .remove_pix_key("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/persons/link-roles/{role_id}",
        "/v1/persons/link-roles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .rename_role("s 1", &harness::sample("PersonLinkRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/persons/emails",
        "/v1/persons/emails",
        &["prefix=s 1", "limit=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .search("s 1")
                    .limit(7)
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
async fn calls_2() {
    let mut t = Contract::calls().await;
    t.call(
        "PUT",
        "/v1/persons/{person_id}/additional-data",
        "/v1/persons/s%201/additional-data",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .set_additional_data("s 1", &harness::sample("PersonAdditionalDataBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/persons/{person_id}/billing-contact",
        "/v1/persons/s%201/billing-contact",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .set_billing_contact("s 1", &harness::sample("BillingContactBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/persons/{person_id}/bank-accounts/{bank_account_id}/default",
        "/v1/persons/s%201/bank-accounts/s%201/default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .set_default_bank_account("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/pix-keys/{pix_key_id}/main",
        "/v1/pix-keys/s%201/main",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().cadastro().set_main("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/me/bank-accounts/{bank_account_id}/default",
        "/v1/me/bank-accounts/s%201/default",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .set_my_default_bank_account("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/persons/settings",
        "/v1/persons/settings",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .set_settings(&harness::sample("SetSettingsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/persons/{person_id}/tags",
        "/v1/persons/s%201/tags",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .set_tags("s 1", &harness::sample("PersonTagsBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/persons/{person_id}/merges/{duplicate_person_id}",
        "/v1/persons/s%201/merges/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .unmerge("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/addresses/{address_id}",
        "/v1/addresses/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .update_address("s 1", &harness::sample("AddressUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/emails/{email_id}",
        "/v1/emails/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .update_email("s 1", &harness::sample("EmailUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/persons/links/{link_id}",
        "/v1/persons/links/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .update_link("s 1", &harness::sample("PersonLinkUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/persons/{person_id}",
        "/v1/persons/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .update_person("s 1", &harness::sample("PersonUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/phones/{phone_id}",
        "/v1/phones/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .update_phone("s 1", &harness::sample("PhoneUpdateBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/persons/{person_id}/individual-details",
        "/v1/persons/s%201/individual-details",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .upsert_individual("s 1", &harness::sample("PersonIndividualBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/persons/{person_id}/legal-details",
        "/v1/persons/s%201/legal-details",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cadastro()
                    .upsert_legal("s 1", &harness::sample("PersonLegalBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/sales/cash-register/supervisor-check",
        "/v1/sales/cash-register/supervisor-check",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cash_operator()
                    .check_supervisor_pin(&harness::sample("SupervisorCheckBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/members/{member_id}/cash-operator",
        "/v1/members/s%201/cash-operator",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cash_operator()
                    .get_member_cash_operator("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/me/cash-operator",
        "/v1/me/cash-operator",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cash_operator()
                    .get_my_cash_operator()
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/me/cash-operator/pin",
        "/v1/me/cash-operator/pin",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cash_operator()
                    .set_my_cash_pin(&harness::sample("SetMyCashPinBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/members/{member_id}/cash-operator",
        "/v1/members/s%201/cash-operator",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .cash_operator()
                    .update_member_cash_operator(
                        "s 1",
                        &harness::sample("UpdateMemberCashOperatorBody"),
                    )
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/domains",
        "/v1/iam/domains",
        &["include_revoked=true"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .domains()
                    .list()
                    .include_revoked(true)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/domains",
        "/v1/iam/domains",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .domains()
                    .register(&harness::sample("RegisterIamDomainBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/domains/{id}",
        "/v1/iam/domains/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().domains().revoke("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/iam/domains/login-domain-only",
        "/v1/iam/domains/login-domain-only",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .domains()
                    .set_login_domain_only(&harness::sample("LoginDomainOnlyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/domains/{id}/primary",
        "/v1/iam/domains/s%201/primary",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().domains().set_primary("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/domains/{id}/verify",
        "/v1/iam/domains/s%201/verify",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().domains().verify("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/fiscal-period-policy",
        "/v1/fiscal-period-policy",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .fiscal()
                    .get_policy()
                    .organization_id("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/fiscal-period-policy",
        "/v1/fiscal-period-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .fiscal()
                    .set_policy(&harness::sample("SetFiscalPeriodPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/groups/{group_id}/members",
        "/v1/groups/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .groups()
                    .group_add_member("s 1", &harness::sample("AddMemberBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/groups", "/v1/groups", &[], &[], |fz| {
        Box::pin(async move {
            fz.iam()
                .groups()
                .group_create(&harness::sample("CreateGroupBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/groups/{group_id}",
        "/v1/groups/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().groups().group_delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/groups/{group_id}",
        "/v1/groups/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().groups().group_get("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/groups",
        "/v1/groups",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .groups()
                    .group_list("s 1")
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
        "/v1/groups/{group_id}/members",
        "/v1/groups/s%201/members",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .groups()
                    .group_members("s 1")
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
        "DELETE",
        "/v1/groups/{group_id}/members/{member_id}",
        "/v1/groups/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .groups()
                    .group_remove_member("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/groups/{group_id}",
        "/v1/groups/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .groups()
                    .group_update("s 1", &harness::sample("UpdateGroupBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/members/{member_id}/access",
        "/v1/members/s%201/access",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .groups()
                    .member_access("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/iam/idps", "/v1/iam/idps", &[], &[], |fz| {
        Box::pin(async move {
            fz.iam()
                .idps()
                .create(&harness::sample("IdpBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "GET",
        "/v1/iam/sso-policy",
        "/v1/iam/sso-policy",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().idps().get_policy().send().await.map(drop) }),
    )
    .await;
    t.call("GET", "/v1/iam/idps", "/v1/iam/idps", &[], &[], |fz| {
        Box::pin(async move { fz.iam().idps().list().send().await.map(drop) })
    })
    .await;
    t.finish();
}

#[tokio::test]
async fn calls_3() {
    let mut t = Contract::calls().await;
    t.call(
        "DELETE",
        "/v1/iam/idps/{id}",
        "/v1/iam/idps/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().idps().remove("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/iam/sso-policy",
        "/v1/iam/sso-policy",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .idps()
                    .set_policy(&harness::sample("SsoPolicyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/iam/idps/{id}",
        "/v1/iam/idps/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .idps()
                    .update("s 1", &harness::sample("IdpBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/locations/states/{state}/cities",
        "/v1/locations/states/s%201/cities",
        &["country=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .locations()
                    .list_cities("s 1")
                    .country("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/locations/states",
        "/v1/locations/states",
        &["country=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .locations()
                    .list_states()
                    .country("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/locations/postal-code/{code}",
        "/v1/locations/postal-code/s%201",
        &["country=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .locations()
                    .lookup_postal_code("s 1")
                    .country("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/members/{member_id}/roles",
        "/v1/members/s%201/roles",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .assign_role("s 1", &harness::sample("MemberRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/members/{member_id}/units",
        "/v1/members/s%201/units",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .assign_unit("s 1", &harness::sample("MemberUnitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/members", "/v1/members", &[], &[], |fz| {
        Box::pin(async move {
            fz.iam()
                .members()
                .create(&harness::sample("MemberCreateBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/members/{member_id}",
        "/v1/members/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().members().delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/me/preferences/{key}",
        "/v1/me/preferences/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .delete_preference("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/members/{member_id}",
        "/v1/members/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().members().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/me/preferences",
        "/v1/me/preferences",
        &["keys=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .get_preferences()
                    .keys("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/login-invite",
        "/v1/persons/s%201/login-invite",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .invite("s 1", &harness::sample("InviteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/accountant-invite",
        "/v1/persons/s%201/accountant-invite",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .invite_accountant("s 1", &harness::sample("AccountantInviteBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/members",
        "/v1/members",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .list("s 1")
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
        "/v1/accountants",
        "/v1/accountants",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .list_accountants()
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
        "/v1/members/detailed",
        "/v1/members/detailed",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .list_detailed("s 1")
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
        "/v1/members/{member_id}/roles",
        "/v1/members/s%201/roles",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().members().list_roles("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/members/{member_id}/units",
        "/v1/members/s%201/units",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().members().list_units("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/members/me",
        "/v1/members/me",
        &["organization_id=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .my_membership("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/persons/{person_id}/password-reset",
        "/v1/persons/s%201/password-reset",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .password_reset("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/members/{member_id}/permissions",
        "/v1/members/s%201/permissions",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().members().permissions("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PUT",
        "/v1/me/preferences/{key}",
        "/v1/me/preferences/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .put_preference("s 1", &harness::sample("UserPreferencePutBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/users/resolve",
        "/v1/users/resolve",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .resolve_users(&harness::sample("MemberResolveUsersBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/accountants/{link_id}",
        "/v1/accountants/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .revoke_accountant("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/members/{member_id}/roles/{role_id}",
        "/v1/members/s%201/roles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .revoke_role("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/members/{member_id}/units/{unit_id}",
        "/v1/members/s%201/units/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .revoke_unit("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PUT",
        "/v1/members/{member_id}/role",
        "/v1/members/s%201/role",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .set_role("s 1", &harness::sample("MemberRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/members/{member_id}/status",
        "/v1/members/s%201/status",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .members()
                    .update_status("s 1", &harness::sample("MemberStatusBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/organizations",
        "/v1/organizations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .create(&harness::sample("CreateOrganizationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/organizations/{organization_id}",
        "/v1/organizations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .delete("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/organizations/{organization_id}",
        "/v1/organizations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .get_one("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/organizations",
        "/v1/organizations",
        &["parent_filter=7", "parent_organization_id=s 1", "limit=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .list()
                    .parent_filter(7)
                    .parent_organization_id("s 1")
                    .limit(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/organizations/all",
        "/v1/organizations/all",
        &["parent_filter=7", "parent_organization_id=s 1", "limit=7"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .list_all_organizations()
                    .parent_filter(7)
                    .parent_organization_id("s 1")
                    .limit(7)
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/organizations/{organization_id}/subtree",
        "/v1/organizations/s%201/subtree",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .subtree("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/organizations/{organization_id}",
        "/v1/organizations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .organizations()
                    .update("s 1", &harness::sample("UpdateOrganizationBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/partner/verifications/{id}/check",
        "/v1/partner/verifications/s%201/check",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .parceiros()
                    .check_verification("s 1", &harness::sample("PartnerCheckVerificationDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/partner/organizations",
        "/v1/partner/organizations",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .parceiros()
                    .create_organization(&harness::sample("PartnerCreateOrganizationDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/partner/organizations/{id}",
        "/v1/partner/organizations/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .parceiros()
                    .get_organization("s 1")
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
async fn calls_4() {
    let mut t = Contract::calls().await;
    t.call(
        "PUT",
        "/v1/partner/organizations/{id}/modules",
        "/v1/partner/organizations/s%201/modules",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .parceiros()
                    .grant_modules("s 1", &harness::sample("PartnerGrantModulesDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/partner/organizations/{id}/installation",
        "/v1/partner/organizations/s%201/installation",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .parceiros()
                    .preinstall("s 1", &harness::sample("PartnerPreinstallDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/partner/verifications",
        "/v1/partner/verifications",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .parceiros()
                    .send_verification(&harness::sample("PartnerSendVerificationDto"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/publishable-keys/{key_id}/origins",
        "/v1/iam/publishable-keys/s%201/origins",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .publishable_keys()
                    .add_origin("s 1", &harness::sample("PublishableKeyOriginBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/iam/publishable-keys",
        "/v1/iam/publishable-keys",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .publishable_keys()
                    .create(&harness::sample("CreatePublishableKeyBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/iam/publishable-keys",
        "/v1/iam/publishable-keys",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().publishable_keys().list().send().await.map(drop) }),
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/publishable-keys/{key_id}/origins",
        "/v1/iam/publishable-keys/s%201/origins",
        &["origin=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .publishable_keys()
                    .remove_origin("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/iam/publishable-keys/{key_id}",
        "/v1/iam/publishable-keys/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .publishable_keys()
                    .revoke("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/permissions",
        "/v1/permissions",
        &["organization_id=s 1"],
        &[],
        |fz| Box::pin(async move { fz.iam().roles().catalog("s 1").send().await.map(drop) }),
    )
    .await;
    t.call("POST", "/v1/roles", "/v1/roles", &[], &[], |fz| {
        Box::pin(async move {
            fz.iam()
                .roles()
                .create(&harness::sample("CreateRoleBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/roles/{role_id}",
        "/v1/roles/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().roles().delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/roles/{role_id}",
        "/v1/roles/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().roles().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "POST",
        "/v1/roles/{role_id}/permissions",
        "/v1/roles/s%201/permissions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .roles()
                    .grant("s 1", &harness::sample("GrantPermissionBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "GET",
        "/v1/roles",
        "/v1/roles",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .roles()
                    .list("s 1")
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
        "/v1/roles/detailed",
        "/v1/roles/detailed",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .roles()
                    .list_detailed("s 1")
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
        "/v1/roles/{role_id}/permissions",
        "/v1/roles/s%201/permissions",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .roles()
                    .list_permissions("s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/roles/{role_id}/permissions/{action}",
        "/v1/roles/s%201/permissions/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().roles().revoke("s 1", "s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PATCH",
        "/v1/roles/{role_id}",
        "/v1/roles/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .roles()
                    .update("s 1", &harness::sample("UpdateRoleBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/teams/{team_id}/members",
        "/v1/teams/s%201/members",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .teams()
                    .team_add_member("s 1", &harness::sample("AddMemberBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call("POST", "/v1/teams", "/v1/teams", &[], &[], |fz| {
        Box::pin(async move {
            fz.iam()
                .teams()
                .team_create(&harness::sample("CreateGroupBody"))
                .send()
                .await
                .map(drop)
        })
    })
    .await;
    t.call(
        "DELETE",
        "/v1/teams/{team_id}",
        "/v1/teams/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().teams().team_delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/teams/{team_id}",
        "/v1/teams/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().teams().team_get("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/teams",
        "/v1/teams",
        &["organization_id=s 1", "page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .teams()
                    .team_list("s 1")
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
        "/v1/teams/{team_id}/members",
        "/v1/teams/s%201/members",
        &["page_size=7", "page_token=s 1"],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .teams()
                    .team_members("s 1")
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
        "DELETE",
        "/v1/teams/{team_id}/members/{member_id}",
        "/v1/teams/s%201/members/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .teams()
                    .team_remove_member("s 1", "s 1")
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "PATCH",
        "/v1/teams/{team_id}",
        "/v1/teams/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .teams()
                    .team_update("s 1", &harness::sample("UpdateGroupBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "POST",
        "/v1/organization-units",
        "/v1/organization-units",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .units()
                    .create(&harness::sample("CreateOrganizationUnitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.call(
        "DELETE",
        "/v1/organization-units/{unit_id}",
        "/v1/organization-units/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().units().delete("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/organization-units/{unit_id}",
        "/v1/organization-units/s%201",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().units().get_one("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/organization-units",
        "/v1/organization-units",
        &["organization_id=s 1", "limit=7"],
        &[],
        |fz| Box::pin(async move { fz.iam().units().list("s 1").limit(7).send().await.map(drop) }),
    )
    .await;
    t.call(
        "GET",
        "/v1/organization-units/{unit_id}/subtree",
        "/v1/organization-units/s%201/subtree",
        &[],
        &[],
        |fz| Box::pin(async move { fz.iam().units().subtree("s 1").send().await.map(drop) }),
    )
    .await;
    t.call(
        "PATCH",
        "/v1/organization-units/{unit_id}",
        "/v1/organization-units/s%201",
        &[],
        &[],
        |fz| {
            Box::pin(async move {
                fz.iam()
                    .units()
                    .update("s 1", &harness::sample("UpdateOrganizationUnitBody"))
                    .send()
                    .await
                    .map(drop)
            })
        },
    )
    .await;
    t.finish();
}
