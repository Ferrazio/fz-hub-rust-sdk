//! Módulos da API, um por feature.
// Gerado por scripts/generate.ts. Não edite.

#![allow(
    clippy::doc_lazy_continuation,
    clippy::doc_overindented_list_items,
    clippy::doc_markdown
)]
#![allow(
    clippy::new_without_default,
    clippy::should_implement_trait,
    clippy::wrong_self_convention,
    clippy::module_inception
)]
#![allow(
    rustdoc::bare_urls,
    rustdoc::broken_intra_doc_links,
    rustdoc::invalid_html_tags,
    rustdoc::redundant_explicit_links
)]

#[cfg(any(
    feature = "ai",
    feature = "archive",
    feature = "audit",
    feature = "auth",
    feature = "billing",
    feature = "boards",
    feature = "catalog",
    feature = "checkout",
    feature = "client-reports",
    feature = "community",
    feature = "connect",
    feature = "entitlements",
    feature = "fiscal",
    feature = "fleet",
    feature = "flow",
    feature = "health",
    feature = "hooks",
    feature = "hr",
    feature = "iam",
    feature = "integrations",
    feature = "mailer",
    feature = "marketing",
    feature = "marketplace",
    feature = "mcp",
    feature = "mfa",
    feature = "notify",
    feature = "oauth",
    feature = "passkeys",
    feature = "pay",
    feature = "reports",
    feature = "sales",
    feature = "sessions",
    feature = "shipping",
    feature = "sign",
    feature = "social",
    feature = "stock",
    feature = "support",
    feature = "vault",
    feature = "vision",
    feature = "work"
))]
mod shared;

#[cfg(feature = "ai")]
pub mod ai;
#[cfg(feature = "archive")]
pub mod archive;
#[cfg(feature = "audit")]
pub mod audit;
#[cfg(feature = "auth")]
pub mod auth;
#[cfg(feature = "billing")]
pub mod billing;
#[cfg(feature = "boards")]
pub mod boards;
#[cfg(feature = "catalog")]
pub mod catalog;
#[cfg(feature = "checkout")]
pub mod checkout;
#[cfg(feature = "client-reports")]
pub mod client_reports;
#[cfg(feature = "community")]
pub mod community;
#[cfg(feature = "connect")]
pub mod connect;
#[cfg(feature = "entitlements")]
pub mod entitlements;
#[cfg(feature = "fiscal")]
pub mod fiscal;
#[cfg(feature = "fleet")]
pub mod fleet;
#[cfg(feature = "flow")]
pub mod flow;
#[cfg(feature = "health")]
pub mod health;
#[cfg(feature = "hooks")]
pub mod hooks;
#[cfg(feature = "hr")]
pub mod hr;
#[cfg(feature = "iam")]
pub mod iam;
#[cfg(feature = "integrations")]
pub mod integrations;
#[cfg(feature = "mailer")]
pub mod mailer;
#[cfg(feature = "marketing")]
pub mod marketing;
#[cfg(feature = "marketplace")]
pub mod marketplace;
#[cfg(feature = "mcp")]
pub mod mcp;
#[cfg(feature = "mfa")]
pub mod mfa;
#[cfg(feature = "notify")]
pub mod notify;
#[cfg(feature = "oauth")]
pub mod oauth;
#[cfg(feature = "passkeys")]
pub mod passkeys;
#[cfg(feature = "pay")]
pub mod pay;
#[cfg(feature = "reports")]
pub mod reports;
#[cfg(feature = "sales")]
pub mod sales;
#[cfg(feature = "sessions")]
pub mod sessions;
#[cfg(feature = "shipping")]
pub mod shipping;
#[cfg(feature = "sign")]
pub mod sign;
#[cfg(feature = "social")]
pub mod social;
#[cfg(feature = "stock")]
pub mod stock;
#[cfg(feature = "support")]
pub mod support;
#[cfg(feature = "vault")]
pub mod vault;
#[cfg(feature = "vision")]
pub mod vision;
#[cfg(feature = "work")]
pub mod work;

impl crate::Ferrazio {
    /// Módulo `ai`.
    #[cfg(feature = "ai")]
    pub fn ai(&self) -> ai::resources::Ai {
        ai::resources::Ai(self.clone())
    }

    /// Módulo `archive`.
    #[cfg(feature = "archive")]
    pub fn archive(&self) -> archive::resources::Archive {
        archive::resources::Archive(self.clone())
    }

    /// Módulo `audit`.
    #[cfg(feature = "audit")]
    pub fn audit(&self) -> audit::resources::Audit {
        audit::resources::Audit(self.clone())
    }

    /// Módulo `auth`.
    #[cfg(feature = "auth")]
    pub fn auth(&self) -> auth::resources::Auth {
        auth::resources::Auth(self.clone())
    }

    /// Módulo `billing`.
    #[cfg(feature = "billing")]
    pub fn billing(&self) -> billing::resources::Billing {
        billing::resources::Billing(self.clone())
    }

    /// Módulo `boards`.
    #[cfg(feature = "boards")]
    pub fn boards(&self) -> boards::resources::Boards {
        boards::resources::Boards(self.clone())
    }

    /// Módulo `catalog`.
    #[cfg(feature = "catalog")]
    pub fn catalog(&self) -> catalog::resources::Catalog {
        catalog::resources::Catalog(self.clone())
    }

    /// Módulo `checkout`.
    #[cfg(feature = "checkout")]
    pub fn checkout(&self) -> checkout::resources::Checkout {
        checkout::resources::Checkout(self.clone())
    }

    /// Módulo `clientReports`.
    #[cfg(feature = "client-reports")]
    pub fn client_reports(&self) -> client_reports::resources::ClientReports {
        client_reports::resources::ClientReports(self.clone())
    }

    /// Módulo `community`.
    #[cfg(feature = "community")]
    pub fn community(&self) -> community::resources::Community {
        community::resources::Community(self.clone())
    }

    /// Módulo `connect`.
    #[cfg(feature = "connect")]
    pub fn connect(&self) -> connect::resources::Connect {
        connect::resources::Connect(self.clone())
    }

    /// Módulo `entitlements`.
    #[cfg(feature = "entitlements")]
    pub fn entitlements(&self) -> entitlements::resources::Entitlements {
        entitlements::resources::Entitlements(self.clone())
    }

    /// Módulo `fiscal`.
    #[cfg(feature = "fiscal")]
    pub fn fiscal(&self) -> fiscal::resources::Fiscal {
        fiscal::resources::Fiscal(self.clone())
    }

    /// Módulo `fleet`.
    #[cfg(feature = "fleet")]
    pub fn fleet(&self) -> fleet::resources::Fleet {
        fleet::resources::Fleet(self.clone())
    }

    /// Módulo `flow`.
    #[cfg(feature = "flow")]
    pub fn flow(&self) -> flow::resources::Flow {
        flow::resources::Flow(self.clone())
    }

    /// Módulo `health`.
    #[cfg(feature = "health")]
    pub fn health(&self) -> health::resources::Health {
        health::resources::Health(self.clone())
    }

    /// Módulo `hooks`.
    #[cfg(feature = "hooks")]
    pub fn hooks(&self) -> hooks::resources::Hooks {
        hooks::resources::Hooks(self.clone())
    }

    /// Módulo `hr`.
    #[cfg(feature = "hr")]
    pub fn hr(&self) -> hr::resources::Hr {
        hr::resources::Hr(self.clone())
    }

    /// Módulo `iam`.
    #[cfg(feature = "iam")]
    pub fn iam(&self) -> iam::resources::Iam {
        iam::resources::Iam(self.clone())
    }

    /// Módulo `integrations`.
    #[cfg(feature = "integrations")]
    pub fn integrations(&self) -> integrations::resources::Integrations {
        integrations::resources::Integrations(self.clone())
    }

    /// Módulo `mailer`.
    #[cfg(feature = "mailer")]
    pub fn mailer(&self) -> mailer::resources::Mailer {
        mailer::resources::Mailer(self.clone())
    }

    /// Módulo `marketing`.
    #[cfg(feature = "marketing")]
    pub fn marketing(&self) -> marketing::resources::Marketing {
        marketing::resources::Marketing(self.clone())
    }

    /// Módulo `marketplace`.
    #[cfg(feature = "marketplace")]
    pub fn marketplace(&self) -> marketplace::resources::Marketplace {
        marketplace::resources::Marketplace(self.clone())
    }

    /// Módulo `mcp`.
    #[cfg(feature = "mcp")]
    pub fn mcp(&self) -> mcp::resources::Mcp {
        mcp::resources::Mcp(self.clone())
    }

    /// Módulo `mfa`.
    #[cfg(feature = "mfa")]
    pub fn mfa(&self) -> mfa::resources::Mfa {
        mfa::resources::Mfa(self.clone())
    }

    /// Módulo `notify`.
    #[cfg(feature = "notify")]
    pub fn notify(&self) -> notify::resources::Notify {
        notify::resources::Notify(self.clone())
    }

    /// Módulo `oauth`.
    #[cfg(feature = "oauth")]
    pub fn oauth(&self) -> oauth::resources::Oauth {
        oauth::resources::Oauth(self.clone())
    }

    /// Módulo `passkeys`.
    #[cfg(feature = "passkeys")]
    pub fn passkeys(&self) -> passkeys::resources::Passkeys {
        passkeys::resources::Passkeys(self.clone())
    }

    /// Módulo `pay`.
    #[cfg(feature = "pay")]
    pub fn pay(&self) -> pay::resources::Pay {
        pay::resources::Pay(self.clone())
    }

    /// Módulo `reports`.
    #[cfg(feature = "reports")]
    pub fn reports(&self) -> reports::resources::Reports {
        reports::resources::Reports(self.clone())
    }

    /// Módulo `sales`.
    #[cfg(feature = "sales")]
    pub fn sales(&self) -> sales::resources::Sales {
        sales::resources::Sales(self.clone())
    }

    /// Módulo `sessions`.
    #[cfg(feature = "sessions")]
    pub fn sessions(&self) -> sessions::resources::Sessions {
        sessions::resources::Sessions(self.clone())
    }

    /// Módulo `shipping`.
    #[cfg(feature = "shipping")]
    pub fn shipping(&self) -> shipping::resources::Shipping {
        shipping::resources::Shipping(self.clone())
    }

    /// Módulo `sign`.
    #[cfg(feature = "sign")]
    pub fn sign(&self) -> sign::resources::Sign {
        sign::resources::Sign(self.clone())
    }

    /// Módulo `social`.
    #[cfg(feature = "social")]
    pub fn social(&self) -> social::resources::Social {
        social::resources::Social(self.clone())
    }

    /// Módulo `stock`.
    #[cfg(feature = "stock")]
    pub fn stock(&self) -> stock::resources::Stock {
        stock::resources::Stock(self.clone())
    }

    /// Módulo `support`.
    #[cfg(feature = "support")]
    pub fn support(&self) -> support::resources::Support {
        support::resources::Support(self.clone())
    }

    /// Módulo `vault`.
    #[cfg(feature = "vault")]
    pub fn vault(&self) -> vault::resources::Vault {
        vault::resources::Vault(self.clone())
    }

    /// Módulo `vision`.
    #[cfg(feature = "vision")]
    pub fn vision(&self) -> vision::resources::Vision {
        vision::resources::Vision(self.clone())
    }

    /// Módulo `work`.
    #[cfg(feature = "work")]
    pub fn work(&self) -> work::resources::Work {
        work::resources::Work(self.clone())
    }
}
