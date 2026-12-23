// Gerado por scripts/generate.ts. Não edite.

use crate::harness::Contract;

#[test]
fn types() {
    let mut t = Contract::shapes();
    t.shape::<ferrazio::entitlements::EntitlementLevelDto>("EntitlementLevelDto");
    t.shape::<ferrazio::entitlements::EntitlementModuleDto>("EntitlementModuleDto");
    t.shape::<ferrazio::entitlements::EntitlementModuleListDto>("EntitlementModuleListDto");
    t.finish();
}

#[tokio::test]
async fn calls_0() {
    let mut t = Contract::calls().await;
    t.call("GET", "/v1/modules", "/v1/modules", &[], &[], |fz| {
        Box::pin(async move { fz.entitlements().list_modules().send().await.map(drop) })
    })
    .await;
    t.finish();
}
