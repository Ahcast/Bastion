#![forbid(unsafe_code)]

mod admin;
mod config;
mod dashboard;
mod database;
mod document_filename;
mod documents;
mod login_limits;
mod oauth_session;
mod sar;
mod service;

pub use admin::{
    AuditRecord, CoreAdmin, DomainActor, MailOutboxRecord, ModuleRecord, PersonInput, PersonLabel,
    PersonRecord, RolePermissionInput, RoleRecord, SettingRecord, SmtpSettingsInput, UserRecord,
};
pub use config::{AppConfig, ConfigError, DatabaseConfig};
pub use dashboard::{DashboardPeriod, DashboardPoint, DashboardQuery, DashboardWindow};
pub use database::Database;
pub use document_filename::pdf_filename;
pub use documents::{DocumentCompany, DocumentService, MAX_PRIVATE_FILE_BYTES};
pub use oauth_session::{OAuthSessionIdentity, oauth_session_in_transaction};
pub use sar::{SarSettings, SarSettingsRecord, SarStatus};
pub use service::{
    AccessCatalog, AuthCookies, AuthenticatedUser, BootstrapBegin, BootstrapComplete, BusinessMail,
    BusinessMailAttachment, CoreError, CoreService, InvitationDispatch, LoginStart, ModuleAccess,
    ProfileInfo, SecurityEventInfo, SessionInfo, SmtpCredentialInfo, TrustedDeviceInfo,
};
