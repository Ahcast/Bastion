use std::{
    fmt,
    net::{IpAddr, Ipv4Addr},
    sync::Arc,
    time::Duration,
};

use aes_gcm::{Aes256Gcm, KeyInit, Nonce, aead::Aead};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use chrono::{NaiveDateTime, Utc};
use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, Mac};
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{
        Mailbox, SinglePart,
        header::{ContentTransferEncoding, ContentType},
    },
    transport::smtp::authentication::Credentials,
};
use rand::{RngCore, rngs::OsRng};
use serde::Serialize;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use sqlx::{FromRow, MySql, Transaction};
use subtle::ConstantTimeEq;
use tokio::sync::Semaphore;

use crate::{CoreAdmin, Database, admin::validate_person};

type HmacSha1 = Hmac<Sha1>;

const MAX_ACTIVE_SESSIONS: usize = 2;

#[path = "business_mail.rs"]
mod business_mail;
pub use business_mail::{BusinessMail, BusinessMailAttachment};
#[cfg(test)]
#[path = "security_regression.rs"]
mod security_regression;
#[path = "totp_change.rs"]
mod totp_change;

#[derive(Debug)]
pub enum CoreError {
    NotFound,
    PreconditionFailed,
    Invalid,
    InvalidInvitationLink,
    Unauthorized,
    Forbidden,
    Conflict,
    Locked,
    ReauthenticationRequired,
    SessionReplaced,
    Overloaded,
    Internal(sqlx::Error),
    Migration(sqlx::migrate::MigrateError),
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("resource not found"),
            Self::PreconditionFailed => f.write_str("resource version changed"),
            Self::Invalid => f.write_str("invalid request"),
            Self::InvalidInvitationLink => f.write_str("invalid invitation link"),
            Self::Unauthorized => f.write_str("authentication required"),
            Self::Forbidden => f.write_str("operation not allowed"),
            Self::Conflict => f.write_str("resource conflict"),
            Self::Locked => f.write_str("authentication temporarily unavailable"),
            Self::ReauthenticationRequired => f.write_str("additional authentication required"),
            Self::SessionReplaced => f.write_str("session was replaced by another login"),
            Self::Overloaded => f.write_str("service is temporarily busy"),
            Self::Internal(_) => f.write_str("internal service error"),
            Self::Migration(_) => f.write_str("database migration failed"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<sqlx::Error> for CoreError {
    fn from(value: sqlx::Error) -> Self {
        Self::Internal(value)
    }
}

#[derive(Clone)]
pub struct CoreService {
    local_scout_enabled: bool,
    database: Database,
    bootstrap_secret: String,
    public_app_origin: String,
    cipher: Aes256Gcm,
    dummy_password_hash: String,
    password_kdf_semaphore: Arc<Semaphore>,
    login_limits: Arc<crate::login_limits::LoginLimits>,
}

#[derive(Debug, Serialize)]
pub struct BootstrapBegin {
    pub setup_token: String,
    pub totp_secret: String,
    pub otpauth_uri: String,
    pub expires_at: NaiveDateTime,
}

#[derive(Debug, Serialize)]
pub struct BootstrapComplete {
    pub recovery_codes: Vec<String>,
    pub status: &'static str,
}

pub enum LoginStart {
    TotpRequired { challenge_token: String },
    Authenticated(AuthCookies),
}

#[derive(Debug)]
pub struct AuthCookies {
    pub session_token: String,
    pub csrf_token: String,
    pub device_token: String,
    pub expires_at: Option<NaiveDateTime>,
    pub keep_logged_in: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct AuthenticatedUser {
    pub id: u64,
    pub person_id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SessionInfo {
    pub id: u64,
    pub device: String,
    pub ip_address: String,
    pub started_at: NaiveDateTime,
    pub last_activity_at: NaiveDateTime,
    pub current: bool,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TrustedDeviceInfo {
    pub id: u64,
    pub device: String,
    pub ip_address: String,
    pub created_at: NaiveDateTime,
    pub last_used_at: NaiveDateTime,
    pub expires_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SecurityEventInfo {
    pub event_type: String,
    pub result: String,
    pub ip_address: String,
    pub device: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProfileInfo {
    pub person_id: u64,
    pub full_name: String,
    pub email: String,
    pub dni: Option<String>,
    pub country_code: Option<String>,
    pub gender: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SmtpCredentialInfo {
    pub smtp_email: String,
    pub configured: bool,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ModuleAccess {
    pub module_id: String,
    pub display_name: String,
}

#[derive(Debug, Serialize)]
pub struct AccessCatalog {
    pub is_system_administrator: bool,
    pub modules: Vec<ModuleAccess>,
    pub permissions: Vec<crate::RolePermissionInput>,
}

#[derive(Debug, Serialize)]
pub struct InvitationDispatch {
    pub user: crate::UserRecord,
    pub delivery_status: &'static str,
}

#[derive(Debug, FromRow)]
struct PendingMail {
    id: u64,
    sender_user_id: u64,
    recipient_email: String,
    subject: String,
    body_ciphertext: Vec<u8>,
    account_token_id: Option<u64>,
}

#[derive(Debug, FromRow)]
struct AuthUser {
    id: u64,
    person_id: u64,
    email: String,
    password_hash: Option<String>,
    status: String,
    totp_enabled: bool,
    totp_secret_enc: Option<Vec<u8>>,
    last_totp_counter: Option<i64>,
    failed_password_count: u32,
    lock_level: u8,
    locked_until: Option<NaiveDateTime>,
    incident_alerted_at: Option<NaiveDateTime>,
}

#[derive(Debug, FromRow)]
struct ChallengeRow {
    id: u64,
    user_id: u64,
    client_ip: String,
    user_agent: String,
    keep_logged_in: bool,
    attempts: u8,
}

#[derive(Debug, FromRow)]
struct SessionRow {
    id: u64,
    user_id: u64,
    person_id: u64,
    full_name: String,
    email: String,
    status: String,
    role_name: String,
    keep_logged_in: bool,
    last_totp_at: NaiveDateTime,
    last_activity_at: NaiveDateTime,
    expires_at: Option<NaiveDateTime>,
    revoked_at: Option<NaiveDateTime>,
    revocation_reason: Option<String>,
}

impl CoreService {
    pub fn database(&self) -> Database {
        self.database.clone()
    }

    pub fn admin(&self) -> CoreAdmin {
        CoreAdmin::new(self.database.clone(), self.local_scout_enabled)
    }

    pub fn new(
        database: Database,
        bootstrap_secret: String,
        data_encryption_key: [u8; 32],
    ) -> Result<Self, CoreError> {
        let salt = SaltString::generate(&mut OsRng);
        let dummy_password_hash = Argon2::default()
            .hash_password(b"constant-time-dummy-password", &salt)
            .map_err(|_| CoreError::Invalid)?
            .to_string();
        let cipher =
            Aes256Gcm::new_from_slice(&data_encryption_key).map_err(|_| CoreError::Invalid)?;
        Ok(Self {
            local_scout_enabled: false,
            database,
            bootstrap_secret,
            public_app_origin: "https://app.castilloit.net".to_owned(),
            cipher,
            dummy_password_hash,
            password_kdf_semaphore: Arc::new(Semaphore::new(4)),
            login_limits: Arc::new(crate::login_limits::LoginLimits::default()),
        })
    }

    async fn password_work<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, CoreError> {
        // Reject overload immediately. The blocking task owns the permit even
        // if the HTTP future is cancelled; started KDF work cannot be aborted.
        let permit = self
            .password_kdf_semaphore
            .clone()
            .try_acquire_owned()
            .map_err(|_| CoreError::Overloaded)?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(|_| CoreError::Overloaded)
    }

    async fn hash_password_async(&self, password: &str) -> Result<String, CoreError> {
        let password = password.to_owned();
        self.password_work(move || hash_password(&password)).await?
    }

    async fn verify_password_async(
        &self,
        password: &str,
        encoded: &str,
    ) -> Result<bool, CoreError> {
        let password = password.to_owned();
        let encoded = encoded.to_owned();
        self.password_work(move || verify_password(&password, &encoded))
            .await
    }

    async fn verify_account_password(
        &self,
        password: &str,
        encoded: Option<&str>,
    ) -> Result<bool, CoreError> {
        let valid = self
            .verify_password_async(password, encoded.unwrap_or(&self.dummy_password_hash))
            .await?;
        Ok(encoded.is_some() && valid)
    }

    pub fn with_public_app_origin(mut self, origin: String) -> Self {
        self.public_app_origin = origin;
        self
    }

    /// Deployment-only switch for the local Scout worker; grants no network identity.
    pub fn with_local_scout_import(mut self, enabled: bool) -> Self {
        self.local_scout_enabled = enabled;
        self
    }

    pub async fn migrate(&self) -> Result<(), CoreError> {
        self.database.migrate().await.map_err(CoreError::Migration)
    }

    pub async fn check_ready(&self) -> Result<(), CoreError> {
        self.database.check_ready().await.map_err(Into::into)
    }

    pub async fn bootstrap_status(&self) -> Result<bool, CoreError> {
        let state = sqlx::query_as::<_, (Option<NaiveDateTime>, Option<NaiveDateTime>)>(
            "SELECT completed_at,pending_expires_at FROM core_bootstrap_state WHERE id=1",
        )
        .fetch_one(&self.database.pool)
        .await?;
        let now = Utc::now().naive_utc();
        Ok(state.0.is_none() && state.1.is_none_or(|expiry| expiry <= now))
    }

    pub async fn begin_bootstrap(
        &self,
        provided_secret: &str,
        full_name: &str,
        email: &str,
        password: &str,
    ) -> Result<BootstrapBegin, CoreError> {
        if !constant_time_text_eq(&self.bootstrap_secret, provided_secret)
            || !self.bootstrap_status().await?
        {
            return Err(CoreError::Forbidden);
        }
        let full_name = full_name.trim();
        let email = normalize_email(email)?;
        validate_password(password)?;
        if full_name.is_empty() || full_name.chars().count() > 180 {
            return Err(CoreError::Invalid);
        }

        let seed = random_bytes::<20>();
        let totp_secret = BASE32_NOPAD.encode(&seed);
        let encrypted_seed = self.encrypt(&totp_secret)?;
        let setup_token = random_token();
        let now = Utc::now().naive_utc();
        let expires_at = now + chrono::Duration::minutes(10);
        let password_hash = self.hash_password_async(password).await?;
        let mut tx = self.database.pool.begin().await?;
        let state=sqlx::query_as::<_,(Option<u64>,Option<NaiveDateTime>,Option<NaiveDateTime>)>("SELECT pending_user_id,pending_expires_at,completed_at FROM core_bootstrap_state WHERE id=1 FOR UPDATE")
            .fetch_one(&mut *tx).await?;
        if state.2.is_some() || state.1.is_some_and(|expiry| expiry > now) {
            return Err(CoreError::Forbidden);
        }
        if let Some(previous_user) = state.0 {
            let previous_person: Option<u64> = sqlx::query_scalar(
                "SELECT person_id FROM users WHERE id=? AND status='setup_pending'",
            )
            .bind(previous_user)
            .fetch_optional(&mut *tx)
            .await?;
            if let Some(person_id) = previous_person {
                sqlx::query("DELETE FROM users WHERE id=?")
                    .bind(previous_user)
                    .execute(&mut *tx)
                    .await?;
                sqlx::query("DELETE FROM persons WHERE id=?")
                    .bind(person_id)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        let role_id: u64 = sqlx::query_scalar(
            "SELECT id FROM roles WHERE system_key='system_administrator' FOR UPDATE",
        )
        .fetch_one(&mut *tx)
        .await?;
        let person_id = sqlx::query("INSERT INTO persons (full_name) VALUES (?)")
            .bind(full_name)
            .execute(&mut *tx)
            .await?
            .last_insert_id();
        let user_id = sqlx::query("INSERT INTO users (person_id, role_id, email, password_hash, status, totp_secret_enc) VALUES (?, ?, ?, ?, 'setup_pending', ?)")
            .bind(person_id).bind(role_id).bind(&email).bind(password_hash).bind(encrypted_seed)
            .execute(&mut *tx).await?.last_insert_id();
        sqlx::query(
            "INSERT INTO bootstrap_setups (user_id, token_hash, expires_at) VALUES (?, ?, ?)",
        )
        .bind(user_id)
        .bind(token_hash(&setup_token).to_vec())
        .bind(expires_at)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE core_bootstrap_state SET pending_user_id=?,pending_expires_at=? WHERE id=1",
        )
        .bind(user_id)
        .bind(expires_at)
        .execute(&mut *tx)
        .await?;
        insert_audit(
            &mut tx,
            Some(user_id),
            "core",
            "bootstrap.begin",
            "user",
            Some(user_id.to_string()),
            "success",
        )
        .await?;
        tx.commit().await?;

        let label = url::form_urlencoded::byte_serialize(email.as_bytes()).collect::<String>();
        Ok(BootstrapBegin {
            setup_token,
            totp_secret: totp_secret.clone(),
            otpauth_uri: format!(
                "otpauth://totp/Bastion:{label}?secret={totp_secret}&issuer=Bastion&algorithm=SHA1&digits=6&period=30"
            ),
            expires_at,
        })
    }

    pub async fn complete_bootstrap(
        &self,
        setup_token: &str,
        code: &str,
    ) -> Result<BootstrapComplete, CoreError> {
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let state = sqlx::query_as::<_, (Option<u64>, Option<NaiveDateTime>)>(
            "SELECT pending_user_id,completed_at FROM core_bootstrap_state WHERE id=1 FOR UPDATE",
        )
        .fetch_one(&mut *tx)
        .await?;
        let row = sqlx::query_as::<_, (u64, Vec<u8>, Option<i64>)>(
            "SELECT s.user_id, u.totp_secret_enc, u.last_totp_counter FROM bootstrap_setups s JOIN users u ON u.id=s.user_id WHERE s.token_hash=? AND s.consumed_at IS NULL AND s.expires_at>? FOR UPDATE"
        ).bind(token_hash(setup_token).to_vec()).bind(now).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        if state.0 != Some(row.0) || state.1.is_some() {
            return Err(CoreError::Unauthorized);
        }
        let seed_text = self.decrypt(&row.1)?;
        let accepted = verify_totp(&seed_text, code, row.2.unwrap_or(-1));
        let Some(counter) = accepted else {
            return Err(CoreError::Unauthorized);
        };

        let recovery_codes = (0..10).map(|_| recovery_code()).collect::<Vec<_>>();
        for code in &recovery_codes {
            sqlx::query("INSERT INTO totp_recovery_codes (user_id, code_hash) VALUES (?, ?)")
                .bind(row.0)
                .bind(token_hash(code).to_vec())
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("UPDATE users SET status='active', totp_enabled=1, last_totp_counter=? WHERE id=? AND status='setup_pending'")
            .bind(counter as i64).bind(row.0).execute(&mut *tx).await?;
        sqlx::query("UPDATE bootstrap_setups SET consumed_at=? WHERE token_hash=?")
            .bind(now)
            .bind(token_hash(setup_token).to_vec())
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE core_bootstrap_state SET pending_user_id=NULL,pending_expires_at=NULL,completed_at=? WHERE id=1")
            .bind(now).execute(&mut *tx).await?;
        insert_audit(
            &mut tx,
            Some(row.0),
            "core",
            "bootstrap.complete",
            "user",
            Some(row.0.to_string()),
            "success",
        )
        .await?;
        tx.commit().await?;
        Ok(BootstrapComplete {
            recovery_codes,
            status: "active",
        })
    }

    pub async fn start_login(
        &self,
        email: &str,
        password: &str,
        ip: &str,
        user_agent: &str,
        keep_logged_in: bool,
        device_token: Option<&str>,
    ) -> Result<LoginStart, CoreError> {
        self.login_limits.admit(ip)?;
        let email = normalize_email(email)?;
        validate_password_input(password)?;
        let mut tx = self.database.pool.begin().await?;
        let user = sqlx::query_as::<_, AuthUser>(
            "SELECT u.id,u.person_id,u.email,u.password_hash,u.status,u.totp_enabled,u.totp_secret_enc,u.last_totp_counter,u.failed_password_count,u.lock_level,u.locked_until,u.incident_alerted_at FROM users u WHERE u.email=? FOR UPDATE"
        ).bind(&email).fetch_optional(&mut *tx).await?;
        let Some(user) = user else {
            tx.commit().await?;
            let _ = self
                .verify_password_async(password, &self.dummy_password_hash)
                .await?;
            self.log_security(None, "password_login", "failed", ip, safe_agent(user_agent))
                .await?;
            return Err(CoreError::Unauthorized);
        };
        if user.status != "active" {
            tx.commit().await?;
            let _ = self
                .verify_password_async(password, &self.dummy_password_hash)
                .await?;
            self.log_security(
                Some(user.id),
                "password_login",
                "failed",
                ip,
                safe_agent(user_agent),
            )
            .await?;
            return Err(CoreError::Unauthorized);
        }
        if user
            .locked_until
            .is_some_and(|until| until > Utc::now().naive_utc())
        {
            tx.commit().await?;
            let _ = self
                .verify_password_async(password, &self.dummy_password_hash)
                .await?;
            return Err(CoreError::Unauthorized);
        }
        let valid_password = self
            .verify_account_password(password, user.password_hash.as_deref())
            .await?;
        if !valid_password {
            self.record_password_failure(&mut tx, &user, ip).await?;
            tx.commit().await?;
            return Err(CoreError::Unauthorized);
        }
        if !user.totp_enabled || user.totp_secret_enc.is_none() {
            tx.commit().await?;
            return Err(CoreError::Forbidden);
        }
        sqlx::query("UPDATE users SET failed_password_count=0, lock_level=0, locked_until=NULL, incident_alerted_at=NULL WHERE id=?")
            .bind(user.id).execute(&mut *tx).await?;
        let now = Utc::now().naive_utc();
        let known = if let Some(raw) = device_token.filter(|t| !t.is_empty()) {
            sqlx::query_as::<_, (u64, String, NaiveDateTime, NaiveDateTime)>(
                "SELECT id,ip_address,expires_at,last_totp_at FROM trusted_devices WHERE user_id=? AND token_hash=? AND revoked_at IS NULL AND expires_at>?"
            ).bind(user.id).bind(token_hash(raw).to_vec()).bind(now).fetch_optional(&mut *tx).await?
        } else {
            None
        };
        let recognized = known
            .as_ref()
            .is_some_and(|(_, trusted_ip, expires, last_totp)| {
                trusted_ip == ip && *expires > now && *last_totp > now - chrono::Duration::days(15)
            });
        let safe_agent = safe_agent(user_agent);
        if recognized {
            let (device_id, _, _, last_totp_at) =
                known.as_ref().expect("recognized trusted device");
            sqlx::query("UPDATE trusted_devices SET last_used_at=? WHERE id=?")
                .bind(now)
                .bind(device_id)
                .execute(&mut *tx)
                .await?;
            let cookies = self
                .create_session(
                    &mut tx,
                    user.id,
                    ip,
                    &safe_agent,
                    keep_logged_in,
                    now,
                    *last_totp_at,
                    Some(device_token.unwrap_or_default().to_owned()),
                )
                .await?;
            tx.commit().await?;
            self.log_security(Some(user.id), "password_login", "success", ip, safe_agent)
                .await?;
            Ok(LoginStart::Authenticated(cookies))
        } else {
            let challenge_token = random_token();
            let expires = now + chrono::Duration::minutes(5);
            sqlx::query("INSERT INTO otp_challenges (user_id,challenge_hash,client_ip,user_agent,keep_logged_in,expires_at) VALUES (?,?,?,?,?,?)")
                .bind(user.id).bind(token_hash(&challenge_token).to_vec()).bind(ip).bind(&safe_agent).bind(keep_logged_in).bind(expires)
                .execute(&mut *tx).await?;
            tx.commit().await?;
            self.log_security(Some(user.id), "totp_required", "pending", ip, safe_agent)
                .await?;
            Ok(LoginStart::TotpRequired { challenge_token })
        }
    }

    pub async fn verify_login_totp(
        &self,
        challenge_token: &str,
        code: &str,
        device_token: Option<&str>,
    ) -> Result<AuthCookies, CoreError> {
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let auth = sqlx::query_as::<_, (Option<Vec<u8>>, Option<i64>)>("SELECT totp_secret_enc,last_totp_counter FROM users WHERE id=(SELECT user_id FROM otp_challenges WHERE challenge_hash=?) AND status='active' AND totp_enabled=1 FOR UPDATE")
            .bind(token_hash(challenge_token).to_vec()).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        let challenge = sqlx::query_as::<_, ChallengeRow>(
            "SELECT id,user_id,client_ip,user_agent,keep_logged_in,attempts FROM otp_challenges WHERE challenge_hash=? AND consumed_at IS NULL AND expires_at>? FOR UPDATE"
        ).bind(token_hash(challenge_token).to_vec()).bind(now).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        if self
            .is_totp_limited(challenge.user_id, &challenge.client_ip)
            .await?
        {
            return Err(CoreError::Locked);
        }
        let seed = auth.0.ok_or(CoreError::Unauthorized)?;
        let seed = self.decrypt(&seed)?;
        let accepted = verify_totp(&seed, code, auth.1.unwrap_or(-1));
        let Some(counter) = accepted else {
            let attempts = challenge.attempts.saturating_add(1);
            let consumed = attempts >= 3;
            sqlx::query("UPDATE otp_challenges SET attempts=?, consumed_at=IF(?, ?, consumed_at) WHERE id=?")
                .bind(attempts).bind(consumed).bind(now).bind(challenge.id).execute(&mut *tx).await?;
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_login','failed',?,?,?)")
                .bind(challenge.user_id).bind(&challenge.client_ip).bind(&challenge.user_agent).bind(now).execute(&mut *tx).await?;
            tx.commit().await?;
            self.record_totp_failure(challenge.user_id, &challenge.client_ip)
                .await?;
            return Err(CoreError::Unauthorized);
        };
        sqlx::query("UPDATE users SET last_totp_counter=? WHERE id=? AND (last_totp_counter IS NULL OR last_totp_counter<?)")
            .bind(counter as i64).bind(challenge.user_id).bind(counter as i64).execute(&mut *tx).await?;
        sqlx::query("UPDATE otp_challenges SET consumed_at=? WHERE id=?")
            .bind(now)
            .bind(challenge.id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_login','success',?,?,?)")
            .bind(challenge.user_id).bind(&challenge.client_ip).bind(&challenge.user_agent).bind(now).execute(&mut *tx).await?;
        let (device, is_new_device) = self
            .trust_device(
                &mut tx,
                challenge.user_id,
                device_token,
                &challenge.client_ip,
                &challenge.user_agent,
                now,
            )
            .await?;
        let mut cookies = self
            .create_session(
                &mut tx,
                challenge.user_id,
                &challenge.client_ip,
                &challenge.user_agent,
                challenge.keep_logged_in,
                now,
                now,
                None,
            )
            .await?;
        tx.commit().await?;
        cookies.device_token = device;
        if is_new_device {
            self.notify_new_device(challenge.user_id).await;
        }
        self.audit(
            Some(challenge.user_id),
            "core",
            "auth.totp",
            "user",
            challenge.user_id.to_string(),
            "success",
        )
        .await?;
        Ok(cookies)
    }

    pub async fn verify_login_recovery_code(
        &self,
        challenge_token: &str,
        code: &str,
        device_token: Option<&str>,
    ) -> Result<AuthCookies, CoreError> {
        if code.len() != 16 || !code.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(CoreError::Unauthorized);
        }
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let active: Option<u64> = sqlx::query_scalar(
            "SELECT id FROM users WHERE id=(SELECT user_id FROM otp_challenges WHERE challenge_hash=?) AND status='active' AND totp_enabled=1 FOR UPDATE",
        )
        .bind(token_hash(challenge_token).to_vec())
        .fetch_optional(&mut *tx)
        .await?;
        if active.is_none() {
            return Err(CoreError::Unauthorized);
        }
        let challenge=sqlx::query_as::<_,ChallengeRow>("SELECT id,user_id,client_ip,user_agent,keep_logged_in,attempts FROM otp_challenges WHERE challenge_hash=? AND consumed_at IS NULL AND expires_at>? FOR UPDATE")
            .bind(token_hash(challenge_token).to_vec()).bind(now).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        if self
            .is_totp_limited(challenge.user_id, &challenge.client_ip)
            .await?
        {
            return Err(CoreError::Locked);
        }
        let code_hash = token_hash(&code.to_ascii_uppercase()).to_vec();
        let recovery=sqlx::query_scalar::<_,u64>("SELECT id FROM totp_recovery_codes WHERE user_id=? AND code_hash=? AND consumed_at IS NULL FOR UPDATE")
            .bind(challenge.user_id).bind(&code_hash).fetch_optional(&mut *tx).await?;
        let Some(recovery_id) = recovery else {
            let attempts = challenge.attempts.saturating_add(1);
            let consumed = attempts >= 3;
            sqlx::query(
                "UPDATE otp_challenges SET attempts=?,consumed_at=IF(?, ?, consumed_at) WHERE id=?",
            )
            .bind(attempts)
            .bind(consumed)
            .bind(now)
            .bind(challenge.id)
            .execute(&mut *tx)
            .await?;
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'recovery_login','failed',?,?,?)").bind(challenge.user_id).bind(&challenge.client_ip).bind(&challenge.user_agent).bind(now).execute(&mut *tx).await?;
            tx.commit().await?;
            self.record_totp_failure(challenge.user_id, &challenge.client_ip)
                .await?;
            return Err(CoreError::Unauthorized);
        };
        sqlx::query(
            "UPDATE totp_recovery_codes SET consumed_at=? WHERE id=? AND consumed_at IS NULL",
        )
        .bind(now)
        .bind(recovery_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE otp_challenges SET consumed_at=? WHERE id=?")
            .bind(now)
            .bind(challenge.id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'recovery_login','success',?,?,?)").bind(challenge.user_id).bind(&challenge.client_ip).bind(&challenge.user_agent).bind(now).execute(&mut *tx).await?;
        let (device, is_new_device) = self
            .trust_device(
                &mut tx,
                challenge.user_id,
                device_token,
                &challenge.client_ip,
                &challenge.user_agent,
                now,
            )
            .await?;
        let mut cookies = self
            .create_session(
                &mut tx,
                challenge.user_id,
                &challenge.client_ip,
                &challenge.user_agent,
                challenge.keep_logged_in,
                now,
                now,
                None,
            )
            .await?;
        tx.commit().await?;
        cookies.device_token = device;
        if is_new_device {
            self.notify_new_device(challenge.user_id).await;
        }
        self.audit(
            Some(challenge.user_id),
            "core",
            "auth.recovery_code",
            "user",
            challenge.user_id.to_string(),
            "success",
        )
        .await?;
        Ok(cookies)
    }

    pub async fn authenticate(&self, session_token: &str) -> Result<AuthenticatedUser, CoreError> {
        if session_token.is_empty() {
            return Err(CoreError::Unauthorized);
        }
        let now = Utc::now().naive_utc();
        let hash = token_hash(session_token).to_vec();
        let row = sqlx::query_as::<_, SessionRow>(
            "SELECT s.id,s.user_id,u.person_id,p.full_name,u.email,u.status,r.name AS role_name,s.keep_logged_in,s.last_totp_at,s.last_activity_at,s.expires_at,s.revoked_at,s.revocation_reason FROM sessions s JOIN users u ON u.id=s.user_id JOIN roles r ON r.id=u.role_id JOIN persons p ON p.id=u.person_id WHERE s.token_hash=?"
        ).bind(&hash).fetch_optional(&self.database.pool).await?.ok_or(CoreError::Unauthorized)?;
        if row.revoked_at.is_some() {
            return if row.revocation_reason.as_deref() == Some("replaced") {
                Err(CoreError::SessionReplaced)
            } else {
                Err(CoreError::Unauthorized)
            };
        }
        if row.status != "active"
            || row.expires_at.is_some_and(|e| e <= now)
            || (!row.keep_logged_in && row.last_activity_at + chrono::Duration::hours(24) <= now)
        {
            sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='expired' WHERE id=? AND revoked_at IS NULL").bind(now).bind(row.id).execute(&self.database.pool).await?;
            return Err(CoreError::Unauthorized);
        }
        if row.last_totp_at + chrono::Duration::days(15) <= now {
            return Err(CoreError::ReauthenticationRequired);
        }
        sqlx::query("UPDATE sessions SET last_activity_at=? WHERE id=? AND revoked_at IS NULL")
            .bind(now)
            .bind(row.id)
            .execute(&self.database.pool)
            .await?;
        Ok(AuthenticatedUser {
            id: row.user_id,
            person_id: row.person_id,
            name: row.full_name,
            email: row.email,
            role: row.role_name,
        })
    }

    pub async fn current_user(&self, session_token: &str) -> Result<AuthenticatedUser, CoreError> {
        self.authenticate(session_token).await
    }

    pub async fn profile(&self, session_token: &str) -> Result<ProfileInfo, CoreError> {
        let user = self.authenticate(session_token).await?;
        sqlx::query_as::<_,ProfileInfo>("SELECT p.id AS person_id,p.full_name,u.email,p.dni,p.country_code,p.gender FROM persons p JOIN users u ON u.person_id=p.id WHERE u.id=? AND u.status='active'")
            .bind(user.id).fetch_optional(&self.database.pool).await?.ok_or(CoreError::Unauthorized)
    }

    pub async fn access_catalog(&self, session_token: &str) -> Result<AccessCatalog, CoreError> {
        let user = self.authenticate(session_token).await?;
        let system_key=sqlx::query_scalar::<_,Option<String>>("SELECT r.system_key FROM users u JOIN roles r ON r.id=u.role_id WHERE u.id=? AND u.status='active'")
            .bind(user.id).fetch_optional(&self.database.pool).await?.ok_or(CoreError::Unauthorized)?;
        let is_admin = system_key.as_deref() == Some("system_administrator");
        let modules = if is_admin {
            sqlx::query_as::<_,ModuleAccess>("SELECT m.module_id,m.display_name FROM module_registry m WHERE m.included_in_release=1 AND m.environment_allowed=1 AND m.enabled=1 ORDER BY m.display_name,m.module_id")
                .fetch_all(&self.database.pool).await?
        } else {
            sqlx::query_as::<_,ModuleAccess>("SELECT DISTINCT m.module_id,m.display_name FROM module_registry m JOIN role_permissions rp ON rp.module_id=m.module_id JOIN users u ON u.role_id=rp.role_id WHERE u.id=? AND u.status='active' AND m.included_in_release=1 AND m.environment_allowed=1 AND m.enabled=1 ORDER BY m.display_name,m.module_id")
                .bind(user.id).fetch_all(&self.database.pool).await?
        };
        let permissions = if is_admin {
            Vec::new()
        } else {
            sqlx::query_as::<_,crate::RolePermissionInput>("SELECT rp.module_id,rp.scope_key,rp.capability FROM role_permissions rp JOIN users u ON u.role_id=rp.role_id WHERE u.id=? AND u.status='active' ORDER BY rp.module_id,rp.scope_key,rp.capability")
                .bind(user.id).fetch_all(&self.database.pool).await?
        };
        Ok(AccessCatalog {
            is_system_administrator: is_admin,
            modules,
            permissions,
        })
    }

    pub async fn update_profile(
        &self,
        session_token: &str,
        input: crate::PersonInput,
    ) -> Result<ProfileInfo, CoreError> {
        let user = self.authenticate(session_token).await?;
        let input = validate_person(input)?;
        let mut tx = self.database.pool.begin().await?;
        let current: Option<u64> = sqlx::query_scalar(
            "SELECT person_id FROM users WHERE id=? AND status='active' FOR UPDATE",
        )
        .bind(user.id)
        .fetch_optional(&mut *tx)
        .await?;
        let person_id = current.ok_or(CoreError::Unauthorized)?;
        let result =
            sqlx::query("UPDATE persons SET full_name=?,dni=?,country_code=?,gender=? WHERE id=?")
                .bind(&input.full_name)
                .bind(&input.dni)
                .bind(&input.country_code)
                .bind(&input.gender)
                .bind(person_id)
                .execute(&mut *tx)
                .await;
        match result {
            Ok(r) if r.rows_affected() > 0 => {}
            Ok(_) => return Err(CoreError::Conflict),
            Err(error) => return Err(map_unique_conflict(error)),
        }
        insert_audit(
            &mut tx,
            Some(user.id),
            "core",
            "account.profile.update",
            "person",
            Some(person_id.to_string()),
            "success",
        )
        .await?;
        let profile = sqlx::query_as::<_,ProfileInfo>("SELECT p.id AS person_id,p.full_name,u.email,p.dni,p.country_code,p.gender FROM persons p JOIN users u ON u.person_id=p.id WHERE u.id=?")
            .bind(user.id).fetch_one(&mut *tx).await?;
        tx.commit().await?;
        Ok(profile)
    }

    pub async fn change_password(
        &self,
        session_token: &str,
        current_password: &str,
        new_password: &str,
        totp_code: &str,
        ip: &str,
        user_agent: &str,
    ) -> Result<(), CoreError> {
        validate_password(new_password)?;
        validate_password_input(current_password)?;
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let row = sqlx::query_as::<_,(u64,u64,Option<String>,Option<Vec<u8>>,Option<i64>)>(
            "SELECT s.id,u.id,u.password_hash,u.totp_secret_enc,u.last_totp_counter FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=? AND s.revoked_at IS NULL AND u.status='active' AND (s.expires_at IS NULL OR s.expires_at>?) AND (s.keep_logged_in=1 OR s.last_activity_at>?-INTERVAL 24 HOUR) FOR UPDATE"
        ).bind(token_hash(session_token).to_vec()).bind(now).bind(now).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        if self.is_totp_limited(row.1, ip).await? {
            return Err(CoreError::Locked);
        }
        if !self
            .verify_account_password(current_password, row.2.as_deref())
            .await?
        {
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'password_change','failed',?,?,?)")
                .bind(row.1).bind(ip).bind(safe_agent(user_agent)).bind(now).execute(&mut *tx).await?;
            tx.commit().await?;
            return Err(CoreError::Unauthorized);
        }
        let secret = self.decrypt(row.3.as_deref().ok_or(CoreError::Unauthorized)?)?;
        let Some(counter) = verify_totp(&secret, totp_code, row.4.unwrap_or(-1)) else {
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_sensitive_action','failed',?,?,?)")
                .bind(row.1).bind(ip).bind(safe_agent(user_agent)).bind(now).execute(&mut *tx).await?;
            tx.commit().await?;
            self.record_totp_failure(row.1, ip).await?;
            return Err(CoreError::Unauthorized);
        };
        let password_hash = self.hash_password_async(new_password).await?;
        sqlx::query("UPDATE users SET password_hash=?,last_totp_counter=? WHERE id=?")
            .bind(password_hash)
            .bind(counter as i64)
            .bind(row.1)
            .execute(&mut *tx)
            .await?;
        Self::supersede_account_links(&mut tx, row.1, "password_reset", now).await?;
        sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='password_changed' WHERE user_id=? AND revoked_at IS NULL")
            .bind(now).bind(row.1).execute(&mut *tx).await?;
        sqlx::query("UPDATE oauth_grants SET revoked_at=?,revocation_reason='password_changed' WHERE user_id=? AND revoked_at IS NULL")
            .bind(now).bind(row.1).execute(&mut *tx).await?;
        sqlx::query(
            "UPDATE trusted_devices SET revoked_at=? WHERE user_id=? AND revoked_at IS NULL",
        )
        .bind(now)
        .bind(row.1)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE otp_challenges SET consumed_at=? WHERE user_id=? AND consumed_at IS NULL",
        )
        .bind(now)
        .bind(row.1)
        .execute(&mut *tx)
        .await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'password_change','success',?,?,?)")
            .bind(row.1).bind(ip).bind(safe_agent(user_agent)).bind(now).execute(&mut *tx).await?;
        insert_audit(
            &mut tx,
            Some(row.1),
            "core",
            "account.password.change",
            "user",
            Some(row.1.to_string()),
            "success",
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn smtp_credentials(
        &self,
        session_token: &str,
    ) -> Result<Option<SmtpCredentialInfo>, CoreError> {
        let user = self.authenticate(session_token).await?;
        sqlx::query_as::<_,SmtpCredentialInfo>("SELECT smtp_email,1 AS configured,updated_at FROM user_smtp_credentials WHERE user_id=?")
            .bind(user.id).fetch_optional(&self.database.pool).await.map_err(Into::into)
    }

    pub async fn save_smtp_credentials(
        &self,
        session_token: &str,
        smtp_email: &str,
        smtp_password: Option<&str>,
    ) -> Result<SmtpCredentialInfo, CoreError> {
        let user = self.authenticate(session_token).await?;
        let email = normalize_email(smtp_email)?;
        if let Some(password) = smtp_password {
            if password.is_empty() || password.len() > 1024 {
                return Err(CoreError::Invalid);
            }
            let ciphertext = self.encrypt(password)?;
            sqlx::query("INSERT INTO user_smtp_credentials (user_id,smtp_email,password_ciphertext) VALUES (?,?,?) ON DUPLICATE KEY UPDATE smtp_email=VALUES(smtp_email),password_ciphertext=VALUES(password_ciphertext)")
                .bind(user.id).bind(email).bind(ciphertext).execute(&self.database.pool).await?;
        } else {
            let exists: Option<u64> =
                sqlx::query_scalar("SELECT user_id FROM user_smtp_credentials WHERE user_id=?")
                    .bind(user.id)
                    .fetch_optional(&self.database.pool)
                    .await?;
            if exists.is_none() {
                return Err(CoreError::Invalid);
            }
            sqlx::query("UPDATE user_smtp_credentials SET smtp_email=? WHERE user_id=?")
                .bind(email)
                .bind(user.id)
                .execute(&self.database.pool)
                .await?;
        }
        self.audit(
            Some(user.id),
            "core",
            "account.smtp.update",
            "user",
            user.id.to_string(),
            "success",
        )
        .await?;
        sqlx::query_as::<_,SmtpCredentialInfo>("SELECT smtp_email,1 AS configured,updated_at FROM user_smtp_credentials WHERE user_id=?")
            .bind(user.id).fetch_one(&self.database.pool).await.map_err(Into::into)
    }

    pub async fn create_user_with_invitation(
        &self,
        administrator_id: u64,
        person_id: u64,
        role_id: u64,
        email: &str,
    ) -> Result<InvitationDispatch, CoreError> {
        let user = self
            .admin()
            .create_user(administrator_id, person_id, role_id, email)
            .await?;
        self.dispatch_invitation(administrator_id, user.id).await?;
        Ok(InvitationDispatch {
            user,
            delivery_status: "queued",
        })
    }

    pub async fn dispatch_invitation(
        &self,
        administrator_id: u64,
        user_id: u64,
    ) -> Result<(), CoreError> {
        self.require_system_administrator(administrator_id).await?;
        let mut tx = self.database.pool.begin().await?;
        let (email, status) = sqlx::query_as::<_, (String, String)>(
            "SELECT email,status FROM users WHERE id=? FOR UPDATE",
        )
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(CoreError::Invalid)?;
        if !matches!(status.as_str(), "invitation_pending" | "totp_setup_pending") {
            return Err(CoreError::Conflict);
        }
        let now = Utc::now().naive_utc();
        if status == "totp_setup_pending" {
            sqlx::query("UPDATE totp_enrollment_tokens SET consumed_at=? WHERE user_id=? AND consumed_at IS NULL")
                .bind(now).bind(user_id).execute(&mut *tx).await?;
            sqlx::query("UPDATE users SET status='invitation_pending',password_hash=NULL,totp_secret_enc=NULL,totp_enabled=0 WHERE id=?")
                .bind(user_id).execute(&mut *tx).await?;
        }
        Self::supersede_account_links(&mut tx, user_id, "invitation", now).await?;
        self.queue_account_email(&mut tx, administrator_id, user_id, "invitation", None, &email,
            "Activa tu cuenta de Bastion",
            "Se creó una cuenta para ti. Actívala y configura tu autenticador TOTP desde el siguiente enlace. El enlace vence 24 horas después de su envío.", now).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn request_password_reset(&self, email: &str, ip: &str) -> Result<(), CoreError> {
        let Ok(email) = normalize_email(email) else {
            return Ok(());
        };
        let now = Utc::now().naive_utc();
        let since = now - chrono::Duration::minutes(15);
        let requests:i64=sqlx::query_scalar("SELECT COUNT(*) FROM security_events WHERE ip_address=? AND event_type='password_reset_request' AND created_at>?").bind(ip).bind(since).fetch_one(&self.database.pool).await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (NULL,'password_reset_request','received',?,'',?)").bind(ip).bind(now).execute(&self.database.pool).await?;
        if requests >= 5 {
            return Ok(());
        }
        let user = sqlx::query_as::<_, (u64, Option<u64>, String)>(
            "SELECT id,created_by,status FROM users WHERE email=? AND status IN ('active','invitation_pending','totp_setup_pending')",
        )
        .bind(&email)
        .fetch_optional(&self.database.pool)
        .await?;
        let Some((user_id, creator_id, status)) = user else {
            return Ok(());
        };
        // The bootstrap administrator has no creator. Only that active
        // administrator's own configured SMTP may send its recovery message;
        // never select another administrator or a shared fallback account.
        let sender_id = if let Some(creator_id) = creator_id {
            creator_id
        } else {
            let own_sender: Option<u64> = sqlx::query_scalar("SELECT u.id FROM users u JOIN roles r ON r.id=u.role_id JOIN user_smtp_credentials c ON c.user_id=u.id WHERE u.id=? AND u.created_by IS NULL AND u.status='active' AND r.system_key='system_administrator'")
                .bind(user_id).fetch_optional(&self.database.pool).await?;
            let Some(sender_id) = own_sender else {
                return Ok(());
            };
            sender_id
        };
        if status == "active" {
            let address: String = sqlx::query_scalar("SELECT email FROM users WHERE id=?")
                .bind(user_id)
                .fetch_one(&self.database.pool)
                .await?;
            self.enqueue_account_email(sender_id,user_id,"password_reset",None,&address,"Restablece tu contraseña de Bastion","Recibimos una solicitud para cambiar la contraseña de tu cuenta. Si la hiciste, continúa desde este enlace. Vence una hora después de su envío. Si no solicitaste el cambio, ignora este mensaje.").await?;
            return Ok(());
        }

        let mut tx = self.database.pool.begin().await?;
        let address: Option<String> = sqlx::query_scalar("SELECT email FROM users WHERE id=? AND email=? AND status IN ('invitation_pending','totp_setup_pending') FOR UPDATE")
            .bind(user_id).bind(&email).fetch_optional(&mut *tx).await?;
        let Some(address) = address else {
            return Ok(());
        };
        let recent: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM security_events WHERE user_id=? AND event_type='activation_link_request' AND created_at>?)")
            .bind(user_id).bind(now - chrono::Duration::minutes(1)).fetch_one(&mut *tx).await?;
        if recent {
            return Ok(());
        }
        // The existing setup and delivered links remain valid until one link is used.
        self.queue_account_email(&mut tx, sender_id, user_id, "invitation", None, &address,
            "Continúa la activación de tu cuenta de Bastion",
            "Usa este enlace para definir tu contraseña y completar el autenticador TOTP. Vence 24 horas después de su envío. Si no lo solicitaste, ignora este mensaje.", now).await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'activation_link_request','success',?,'',?)")
            .bind(user_id).bind(ip).bind(now).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn complete_password_reset(
        &self,
        token: &str,
        new_password: &str,
        ip: &str,
    ) -> Result<(), CoreError> {
        validate_password(new_password)?;
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let row=sqlx::query_as::<_,(u64,u64)>("SELECT t.id,t.user_id FROM account_tokens t JOIN users u ON u.id=t.user_id WHERE t.token_hash=? AND t.token_type='password_reset' AND t.mailed_at IS NOT NULL AND t.expires_at>? AND t.consumed_at IS NULL AND u.status='active' FOR UPDATE")
            .bind(token_hash(token).to_vec()).bind(now).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        let password_hash = self.hash_password_async(new_password).await?;
        sqlx::query("UPDATE users SET password_hash=? WHERE id=? AND status='active'")
            .bind(password_hash)
            .bind(row.1)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE account_tokens SET consumed_at=? WHERE id=?")
            .bind(now)
            .bind(row.0)
            .execute(&mut *tx)
            .await?;
        Self::supersede_account_links(&mut tx, row.1, "password_reset", now).await?;
        revoke_user_access(&mut tx, row.1, now, "password_changed").await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'password_reset','success',?,'',?)").bind(row.1).bind(ip).bind(now).execute(&mut *tx).await?;
        insert_audit(
            &mut tx,
            Some(row.1),
            "core",
            "account.password.reset",
            "user",
            Some(row.1.to_string()),
            "success",
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn begin_invitation_activation(
        &self,
        invitation_token: &str,
        password: &str,
    ) -> Result<BootstrapBegin, CoreError> {
        if invitation_token.len() != 43
            || !base64::Engine::decode(
                &base64::engine::general_purpose::URL_SAFE_NO_PAD,
                invitation_token,
            )
            .is_ok_and(|bytes| bytes.len() == 32)
        {
            tracing::warn!(
                action = "account.invitation.accept",
                reason = "malformed_token",
                token_length = invitation_token.len(),
                "invitation activation rejected"
            );
            return Err(CoreError::InvalidInvitationLink);
        }
        validate_password(password)?;
        let password_hash = self.hash_password_async(password).await?;
        let now = Utc::now().naive_utc();
        let seed = BASE32_NOPAD.encode(&random_bytes::<20>());
        let encrypted_seed = self.encrypt(&seed)?;
        let setup_token = random_token();
        let expires_at = now + chrono::Duration::minutes(10);
        let mut tx = self.database.pool.begin().await?;
        let invitation_hash = token_hash(invitation_token).to_vec();
        let candidate: Option<u64> = sqlx::query_scalar(
            "SELECT user_id FROM account_tokens WHERE token_hash=? AND token_type='invitation'",
        )
        .bind(&invitation_hash)
        .fetch_optional(&mut *tx)
        .await?;
        let row = if let Some(user_id) = candidate {
            let email: Option<String> = sqlx::query_scalar("SELECT email FROM users WHERE id=? AND status IN ('invitation_pending','totp_setup_pending') FOR UPDATE")
                .bind(user_id).fetch_optional(&mut *tx).await?;
            let eligible: Option<u64> = sqlx::query_scalar("SELECT id FROM account_tokens WHERE user_id=? AND token_hash=? AND token_type='invitation' AND mailed_at IS NOT NULL AND expires_at>? AND consumed_at IS NULL FOR UPDATE")
                .bind(user_id).bind(&invitation_hash).bind(now).fetch_optional(&mut *tx).await?;
            email
                .filter(|_| eligible.is_some())
                .map(|email| (user_id, email))
        } else {
            None
        };
        let Some(row) = row else {
            // Restricted diagnostics only: never log the link, token/hash, password,
            // email, or account identifier. Keep the public failure indistinguishable.
            let reason: Option<String> = sqlx::query_scalar("SELECT CASE WHEN t.consumed_at IS NOT NULL THEN 'consumed_or_replaced' WHEN t.mailed_at IS NULL THEN 'not_mailed' WHEN t.expires_at IS NULL OR t.expires_at<=? THEN 'expired' WHEN u.status NOT IN ('invitation_pending','totp_setup_pending') THEN 'account_not_pending' ELSE 'eligibility_query_mismatch' END FROM account_tokens t JOIN users u ON u.id=t.user_id WHERE t.token_hash=? AND t.token_type='invitation'")
                .bind(now).bind(&invitation_hash).fetch_optional(&mut *tx).await?;
            tracing::warn!(
                action = "account.invitation.accept",
                reason = reason.as_deref().unwrap_or("unrecognized_token"),
                token_length = invitation_token.len(),
                token_format_valid = base64::Engine::decode(
                    &base64::engine::general_purpose::URL_SAFE_NO_PAD,
                    invitation_token
                )
                .is_ok_and(|bytes| bytes.len() == 32),
                "invitation activation rejected"
            );
            return Err(CoreError::Unauthorized);
        };
        let (user_id, email) = row;
        Self::supersede_account_links(&mut tx, user_id, "invitation", now).await?;
        sqlx::query("UPDATE totp_enrollment_tokens SET consumed_at=? WHERE user_id=? AND token_type='invitation' AND consumed_at IS NULL")
            .bind(now).bind(user_id).execute(&mut *tx).await?;
        sqlx::query("UPDATE users SET password_hash=?,totp_secret_enc=?,totp_enabled=0,status='totp_setup_pending' WHERE id=?")
            .bind(password_hash).bind(&encrypted_seed).bind(user_id).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO totp_enrollment_tokens (user_id,token_hash,secret_ciphertext,token_type,expires_at) VALUES (?,?,?,'invitation',?)")
            .bind(user_id).bind(token_hash(&setup_token).to_vec()).bind(&encrypted_seed).bind(expires_at).execute(&mut *tx).await?;
        insert_audit(
            &mut tx,
            Some(user_id),
            "core",
            "account.invitation.accept",
            "user",
            Some(user_id.to_string()),
            "success",
        )
        .await?;
        tx.commit().await?;
        let label = url::form_urlencoded::byte_serialize(email.as_bytes()).collect::<String>();
        Ok(BootstrapBegin {
            setup_token,
            totp_secret: seed.clone(),
            otpauth_uri: format!(
                "otpauth://totp/Bastion:{label}?secret={seed}&issuer=Bastion&algorithm=SHA1&digits=6&period=30"
            ),
            expires_at,
        })
    }

    pub async fn complete_invitation_activation(
        &self,
        setup_token: &str,
        code: &str,
    ) -> Result<BootstrapComplete, CoreError> {
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let setup_hash = token_hash(setup_token).to_vec();
        let user_id: u64 = sqlx::query_scalar("SELECT user_id FROM totp_enrollment_tokens WHERE token_hash=? AND token_type='invitation'")
            .bind(&setup_hash).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        let last: Option<i64> = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT last_totp_counter FROM users WHERE id=? AND status='totp_setup_pending' FOR UPDATE",
        )
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(CoreError::Unauthorized)?;
        let (setup_id, ciphertext, attempts)=sqlx::query_as::<_,(u64,Vec<u8>,u8)>("SELECT id,secret_ciphertext,failed_attempts FROM totp_enrollment_tokens WHERE user_id=? AND token_hash=? AND token_type='invitation' AND consumed_at IS NULL AND expires_at>? FOR UPDATE")
            .bind(user_id).bind(&setup_hash).bind(now).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        let secret = self.decrypt(&ciphertext)?;
        let Some(counter) = verify_totp(&secret, code, last.unwrap_or(-1)) else {
            let attempts = attempts.saturating_add(1);
            sqlx::query("UPDATE totp_enrollment_tokens SET failed_attempts=?,consumed_at=IF(?, ?, consumed_at) WHERE id=?")
                .bind(attempts).bind(attempts>=3).bind(now).bind(setup_id).execute(&mut *tx).await?;
            if attempts >= 3 {
                sqlx::query("UPDATE users SET status='invitation_pending',password_hash=NULL,totp_secret_enc=NULL,totp_enabled=0 WHERE id=? AND status='totp_setup_pending'")
                    .bind(user_id).execute(&mut *tx).await?;
            }
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_enrollment','failed','','',?)")
                .bind(user_id).bind(now).execute(&mut *tx).await?;
            tx.commit().await?;
            return Err(CoreError::Unauthorized);
        };
        // A fresh enrollment must replace, rather than extend, any recovery
        // generation left by a prior activation or an older application release.
        sqlx::query(
            "UPDATE totp_recovery_codes SET consumed_at=? WHERE user_id=? AND consumed_at IS NULL",
        )
        .bind(now)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
        let recovery_codes = (0..10).map(|_| recovery_code()).collect::<Vec<_>>();
        for recovery_code in &recovery_codes {
            sqlx::query("INSERT INTO totp_recovery_codes (user_id,code_hash) VALUES (?,?)")
                .bind(user_id)
                .bind(token_hash(recovery_code).to_vec())
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query("UPDATE users SET status='active',totp_enabled=1,last_totp_counter=? WHERE id=? AND status='totp_setup_pending'")
            .bind(counter as i64).bind(user_id).execute(&mut *tx).await?;
        Self::supersede_account_links(&mut tx, user_id, "invitation", now).await?;
        sqlx::query("UPDATE totp_enrollment_tokens SET consumed_at=? WHERE id=?")
            .bind(now)
            .bind(setup_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_enrollment','success','','',?)")
            .bind(user_id).bind(now).execute(&mut *tx).await?;
        insert_audit(
            &mut tx,
            Some(user_id),
            "core",
            "account.activation.complete",
            "user",
            Some(user_id.to_string()),
            "success",
        )
        .await?;
        tx.commit().await?;
        Ok(BootstrapComplete {
            recovery_codes,
            status: "active",
        })
    }

    async fn enqueue_account_email(
        &self,
        sender_user_id: u64,
        user_id: u64,
        token_type: &str,
        target_email: Option<&str>,
        recipient: &str,
        subject: &str,
        body_intro: &str,
    ) -> Result<(), CoreError> {
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        Self::supersede_account_links(&mut tx, user_id, token_type, now).await?;
        self.queue_account_email(
            &mut tx,
            sender_user_id,
            user_id,
            token_type,
            target_email,
            recipient,
            subject,
            body_intro,
            now,
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn supersede_account_links(
        tx: &mut Transaction<'_, MySql>,
        user_id: u64,
        token_type: &str,
        now: NaiveDateTime,
    ) -> Result<(), CoreError> {
        sqlx::query("UPDATE account_tokens SET consumed_at=? WHERE user_id=? AND token_type=? AND consumed_at IS NULL")
            .bind(now).bind(user_id).bind(token_type).execute(&mut **tx).await?;
        sqlx::query("UPDATE mail_outbox SET delivery_status='cancelled',body_ciphertext='' WHERE account_token_id IN (SELECT id FROM account_tokens WHERE user_id=? AND token_type=? AND consumed_at=?) AND delivery_status IN ('pending','failed','delivering')")
            .bind(user_id).bind(token_type).bind(now).execute(&mut **tx).await?;
        Ok(())
    }

    async fn queue_account_email(
        &self,
        tx: &mut Transaction<'_, MySql>,
        sender_user_id: u64,
        user_id: u64,
        token_type: &str,
        target_email: Option<&str>,
        recipient: &str,
        subject: &str,
        body_intro: &str,
        now: NaiveDateTime,
    ) -> Result<(), CoreError> {
        let raw_token = random_token();
        let token_id=sqlx::query("INSERT INTO account_tokens (user_id,token_hash,token_type,target_email,created_by,created_at) VALUES (?,?,?,?,?,?)")
            .bind(user_id).bind(token_hash(&raw_token).to_vec()).bind(token_type).bind(target_email).bind(sender_user_id).bind(now).execute(&mut **tx).await?.last_insert_id();
        let route = if token_type == "invitation" {
            "activate"
        } else {
            "reset-password"
        };
        let link = format!("{}/{route}?token={raw_token}", self.public_app_origin);
        let body = format!("{body_intro}\n\n{link}");
        let encrypted_body = self.encrypt(&body)?;
        sqlx::query("INSERT INTO mail_outbox (kind,sender_user_id,recipient_email,subject,body_ciphertext,account_token_id,delivery_status,available_at,created_at) VALUES (?,?,?,?,?,?,'pending',?,?)")
            .bind(token_type).bind(sender_user_id).bind(recipient).bind(subject).bind(encrypted_body).bind(token_id).bind(now).bind(now).execute(&mut **tx).await?;
        insert_audit(
            tx,
            Some(sender_user_id),
            "core",
            "account.email.queued",
            "user",
            Some(user_id.to_string()),
            "success",
        )
        .await?;
        Ok(())
    }

    async fn require_system_administrator(&self, user_id: u64) -> Result<(), CoreError> {
        let admin:Option<u64>=sqlx::query_scalar("SELECT u.id FROM users u JOIN roles r ON r.id=u.role_id WHERE u.id=? AND u.status='active' AND r.system_key='system_administrator'").bind(user_id).fetch_optional(&self.database.pool).await?;
        if admin.is_some() {
            Ok(())
        } else {
            Err(CoreError::Forbidden)
        }
    }

    /// Check the operator-selected sender without reading SMTP credentials.
    pub async fn mcp_notification_sender_ready(&self, sender_id: u64) -> Result<bool, CoreError> {
        let sender: Option<u64> = sqlx::query_scalar("SELECT u.id FROM users u JOIN roles r ON r.id=u.role_id JOIN user_smtp_credentials c ON c.user_id=u.id WHERE u.id=? AND u.status='active' AND r.system_key='system_administrator'")
            .bind(sender_id).fetch_optional(&self.database.pool).await?;
        Ok(sender.is_some())
    }
    /// Transfer one MCP notice to the existing encrypted outbox. The sender is
    /// explicitly configured by the operator and must remain an active system
    /// administrator with SMTP credentials. This does not send mail itself.
    pub async fn queue_one_mcp_notification(&self, sender_id: u64) -> Result<bool, CoreError> {
        let mut tx = self.database.pool.begin().await?;
        let sender: Option<u64> = sqlx::query_scalar("SELECT u.id FROM users u JOIN roles r ON r.id=u.role_id JOIN user_smtp_credentials c ON c.user_id=u.id WHERE u.id=? AND u.status='active' AND r.system_key='system_administrator' FOR UPDATE")
            .bind(sender_id).fetch_optional(&mut *tx).await?;
        if sender.is_none() {
            tx.commit().await?;
            return Err(CoreError::Invalid);
        }
        let notification: Option<(u64, String, String)> = sqlx::query_as("SELECT n.id,n.kind,u.email FROM admin_notifications n JOIN users u ON u.id=n.recipient_user_id JOIN roles r ON r.id=u.role_id WHERE n.delivery_status='pending' AND n.mail_outbox_id IS NULL AND u.status='active' AND (n.kind='oauth_client_review' OR (n.kind IN ('oauth_client_request','oauth_client_changed') AND r.system_key='system_administrator')) ORDER BY n.id LIMIT 1 FOR UPDATE")
            .fetch_optional(&mut *tx).await?;
        let Some((notification_id, kind, recipient)) = notification else {
            tx.commit().await?;
            return Ok(false);
        };
        let (subject, body) = match kind.as_str() {
            "oauth_client_request" => (
                "Solicitud de cliente MCP",
                "Hay una solicitud de acceso MCP pendiente de revisión en Bastion. Ingresa a Ajustes para revisarla.",
            ),
            "oauth_client_changed" => (
                "Cliente MCP requiere revisión",
                "Cambió la información de un cliente MCP. Revisa su estado en Ajustes de Bastion.",
            ),
            "oauth_client_review" => (
                "Resultado de solicitud MCP",
                "Hay una actualización de tu solicitud de cliente MCP. Ingresa a Bastion para consultar su estado.",
            ),
            _ => return Err(CoreError::Invalid),
        };
        let encrypted = self.encrypt(body)?;
        let mail = sqlx::query("INSERT INTO mail_outbox (kind,sender_user_id,recipient_email,subject,body_ciphertext,delivery_status,available_at,created_at) VALUES ('security_notice',?,?,?,?,'pending',UTC_TIMESTAMP(6),UTC_TIMESTAMP(6))")
            .bind(sender_id).bind(recipient).bind(subject).bind(encrypted).execute(&mut *tx).await?.last_insert_id();
        sqlx::query("UPDATE admin_notifications SET delivery_status='queued',mail_outbox_id=?,last_error_code=NULL WHERE id=? AND delivery_status='pending' AND mail_outbox_id IS NULL")
            .bind(mail).bind(notification_id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Mirror delivery status without treating a queued message as sent.
    pub async fn reconcile_mcp_notification_mail(&self) -> Result<u64, CoreError> {
        let result = sqlx::query("UPDATE admin_notifications n JOIN mail_outbox m ON m.id=n.mail_outbox_id SET n.delivery_status=CASE WHEN m.delivery_status='sent' THEN 'sent' WHEN m.delivery_status IN ('failed','cancelled') THEN 'failed' ELSE 'queued' END,n.last_error_code=m.last_error_code,n.sent_at=m.sent_at WHERE n.kind IN ('oauth_client_request','oauth_client_changed','oauth_client_review') AND n.delivery_status IN ('queued','failed') AND ((m.delivery_status='sent' AND n.delivery_status<>'sent') OR (m.delivery_status IN ('failed','cancelled') AND n.delivery_status<>'failed') OR (m.delivery_status IN ('pending','delivering') AND n.delivery_status='failed'))")
            .execute(&self.database.pool).await?;
        Ok(result.rows_affected())
    }
    pub fn tender_alert_recipient(email: &str) -> Result<String, CoreError> {
        let recipient = normalize_email(email)?;
        recipient
            .parse::<lettre::Address>()
            .map_err(|_| CoreError::Invalid)?;
        Ok(recipient)
    }

    /// Queue a tender alert in the transaction that records its domain receipt.
    pub async fn enqueue_tender_alert(
        &self,
        tx: &mut Transaction<'_, MySql>,
        sender_id: u64,
        recipient_email: &str,
        subject: &str,
        body: &str,
    ) -> Result<u64, CoreError> {
        if subject.chars().count() > 180
            || subject.chars().any(char::is_control)
            || body.len() > 32768
        {
            return Err(CoreError::Invalid);
        }
        let sender: Option<u64> = sqlx::query_scalar("SELECT u.id FROM users u JOIN roles r ON r.id=u.role_id JOIN user_smtp_credentials c ON c.user_id=u.id WHERE u.id=? AND u.status='active' AND r.system_key='system_administrator' FOR UPDATE")
            .bind(sender_id).fetch_optional(&mut **tx).await?;
        let sender = sender.ok_or(CoreError::Invalid)?;
        let recipient = Self::tender_alert_recipient(recipient_email)?;
        let encrypted = self.encrypt(body)?;
        Ok(sqlx::query("INSERT INTO mail_outbox (kind,sender_user_id,recipient_email,subject,body_ciphertext,delivery_status,available_at) VALUES ('tender_alert',?,?,?,?,'pending',UTC_TIMESTAMP(6))")
            .bind(sender).bind(recipient).bind(subject).bind(encrypted).execute(&mut **tx).await?.last_insert_id())
    }

    pub async fn deliver_one_mail(&self) -> Result<bool, CoreError> {
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let mail = sqlx::query_as::<_,PendingMail>("SELECT id,sender_user_id,recipient_email,subject,body_ciphertext,account_token_id FROM mail_outbox WHERE delivery_status IN ('pending','delivering') AND available_at<=? ORDER BY id LIMIT 1 FOR UPDATE")
            .bind(now).fetch_optional(&mut *tx).await?;
        let Some(mail) = mail else {
            tx.commit().await?;
            return Ok(false);
        };
        sqlx::query("UPDATE mail_outbox SET delivery_status='delivering',attempts=attempts+1,available_at=? WHERE id=?")
            .bind(now+chrono::Duration::minutes(5)).bind(mail.id).execute(&mut *tx).await?;
        tx.commit().await?;

        let credentials = sqlx::query_as::<_,(String,Vec<u8>)>("SELECT c.smtp_email,c.password_ciphertext FROM user_smtp_credentials c JOIN users u ON u.id=c.user_id WHERE c.user_id=? AND u.status='active'")
            .bind(mail.sender_user_id).fetch_optional(&self.database.pool).await?;
        let Some((smtp_email, encrypted_password)) = credentials else {
            self.fail_mail(mail.id, "sender_credentials_missing")
                .await?;
            return Ok(true);
        };
        let settings = sqlx::query_as::<_,(String,serde_json::Value)>("SELECT setting_key,value_json FROM settings WHERE module_id='core' AND scope_key='global' AND setting_key IN ('smtp.host','smtp.port','smtp.tls_mode')")
            .fetch_all(&self.database.pool).await?;
        let mut host = None;
        let mut port = None;
        let mut tls_mode = None;
        for (key, value) in settings {
            match key.as_str() {
                "smtp.host" => host = value.as_str().map(str::to_owned),
                "smtp.port" => port = value.as_u64().and_then(|n| u16::try_from(n).ok()),
                "smtp.tls_mode" => tls_mode = value.as_str().map(str::to_owned),
                _ => {}
            }
        }
        let (Some(host), Some(port), Some(tls_mode)) = (host, port, tls_mode) else {
            self.fail_mail(mail.id, "smtp_configuration_missing")
                .await?;
            return Ok(true);
        };
        if !matches!(port, 465 | 587)
            || !matches!(tls_mode.as_str(), "implicit_tls" | "starttls_required")
            || (port == 465) != (tls_mode == "implicit_tls")
        {
            self.fail_mail(mail.id, "smtp_configuration_invalid")
                .await?;
            return Ok(true);
        }
        if !smtp_host_resolves_publicly(&host, port).await {
            self.fail_mail(mail.id, "smtp_host_not_public").await?;
            return Ok(true);
        }
        let password = match self.decrypt(&encrypted_password) {
            Ok(password) => password,
            Err(_) => {
                self.fail_mail(mail.id, "credential_decryption_failed")
                    .await?;
                return Ok(true);
            }
        };
        let body = match self.decrypt(&mail.body_ciphertext) {
            Ok(body) => body,
            Err(_) => {
                self.fail_mail(mail.id, "message_decryption_failed").await?;
                return Ok(true);
            }
        };
        let message = match build_account_message(
            match smtp_email.parse::<Mailbox>() {
                Ok(m) => m,
                Err(_) => {
                    self.fail_mail(mail.id, "sender_address_invalid").await?;
                    return Ok(true);
                }
            },
            match mail.recipient_email.parse::<Mailbox>() {
                Ok(m) => m,
                Err(_) => {
                    self.fail_mail(mail.id, "recipient_address_invalid").await?;
                    return Ok(true);
                }
            },
            mail.subject,
            body,
        ) {
            Ok(message) => message,
            Err(_) => {
                self.fail_mail(mail.id, "message_invalid").await?;
                return Ok(true);
            }
        };
        let builder = match tls_mode.as_str() {
            "implicit_tls" => AsyncSmtpTransport::<Tokio1Executor>::relay(&host),
            "starttls_required" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host),
            _ => unreachable!(),
        };
        let transport = match builder {
            Ok(builder) => builder
                .port(port)
                .credentials(Credentials::new(smtp_email, password))
                .timeout(Some(std::time::Duration::from_secs(15)))
                .build(),
            Err(_) => {
                self.fail_mail(mail.id, "smtp_tls_configuration_invalid")
                    .await?;
                return Ok(true);
            }
        };
        match transport.send(message).await {
            Ok(_) => {
                let mut tx = self.database.pool.begin().await?;
                let sent_at = Utc::now().naive_utc();
                if let Some(token_id) = mail.account_token_id {
                    sqlx::query("UPDATE account_tokens SET mailed_at=?,expires_at=CASE token_type WHEN 'invitation' THEN ?+INTERVAL 24 HOUR WHEN 'password_reset' THEN ?+INTERVAL 1 HOUR WHEN 'email_change' THEN ?+INTERVAL 1 HOUR ELSE expires_at END WHERE id=? AND consumed_at IS NULL")
                        .bind(sent_at).bind(sent_at).bind(sent_at).bind(sent_at).bind(token_id).execute(&mut *tx).await?;
                }
                let delivery = sqlx::query("UPDATE mail_outbox SET delivery_status='sent',sent_at=?,last_error_code=NULL,body_ciphertext='' WHERE id=? AND delivery_status='delivering'")
                    .bind(sent_at).bind(mail.id).execute(&mut *tx).await?;
                if delivery.rows_affected() == 0 {
                    tx.rollback().await?;
                    return Ok(true);
                }
                tx.commit().await?;
            }
            Err(_) => self.fail_mail(mail.id, "smtp_delivery_failed").await?,
        }
        Ok(true)
    }

    async fn fail_mail(&self, mail_id: u64, code: &str) -> Result<(), CoreError> {
        sqlx::query("UPDATE mail_outbox SET delivery_status='failed',last_error_code=?,available_at=UTC_TIMESTAMP(6)+INTERVAL 5 MINUTE WHERE id=? AND delivery_status='delivering'")
            .bind(code).bind(mail_id).execute(&self.database.pool).await?;
        Ok(())
    }

    pub async fn verify_session_totp(
        &self,
        session_token: &str,
        code: &str,
        ip: &str,
        user_agent: &str,
        device_token: Option<&str>,
    ) -> Result<(), CoreError> {
        if session_token.is_empty() {
            return Err(CoreError::Unauthorized);
        }
        let now = Utc::now().naive_utc();
        let mut tx = self.database.pool.begin().await?;
        let row = sqlx::query_as::<_, (u64, u64, Option<Vec<u8>>, Option<i64>, Option<NaiveDateTime>, Option<NaiveDateTime>, bool, NaiveDateTime)>(
            "SELECT s.id,s.user_id,u.totp_secret_enc,u.last_totp_counter,s.revoked_at,s.expires_at,s.keep_logged_in,s.last_activity_at FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=? AND u.status='active' FOR UPDATE"
        ).bind(token_hash(session_token).to_vec()).fetch_optional(&mut *tx).await?.ok_or(CoreError::Unauthorized)?;
        if row.4.is_some()
            || row.5.is_some_and(|e| e <= now)
            || (!row.6 && row.7 + chrono::Duration::hours(24) <= now)
        {
            return Err(CoreError::Unauthorized);
        }
        if self.is_totp_limited(row.1, ip).await? {
            return Err(CoreError::Locked);
        }
        let secret_enc = row.2.ok_or(CoreError::Unauthorized)?;
        let secret = self.decrypt(&secret_enc)?;
        let Some(counter) = verify_totp(&secret, code, row.3.unwrap_or(-1)) else {
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_reauth','failed',?,?,?)")
                .bind(row.1).bind(ip).bind(safe_agent(user_agent)).bind(now).execute(&mut *tx).await?;
            tx.commit().await?;
            self.record_totp_failure(row.1, ip).await?;
            return Err(CoreError::Unauthorized);
        };
        sqlx::query("UPDATE users SET last_totp_counter=? WHERE id=?")
            .bind(counter as i64)
            .bind(row.1)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE sessions SET last_totp_at=?,last_activity_at=? WHERE id=?")
            .bind(now)
            .bind(now)
            .bind(row.0)
            .execute(&mut *tx)
            .await?;
        // Refresh only the presented device on this IP; another session's
        // most recently used device must never inherit this TOTP verification.
        if let Some(device) = device_token.filter(|value| !value.is_empty()) {
            sqlx::query("UPDATE trusted_devices SET last_totp_at=?,expires_at=? WHERE user_id=? AND token_hash=? AND ip_address=? AND revoked_at IS NULL AND expires_at>?")
                .bind(now).bind(now + chrono::Duration::days(15)).bind(row.1).bind(token_hash(device).to_vec()).bind(ip).bind(now).execute(&mut *tx).await?;
        }
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_reauth','success',?,?,?)")
            .bind(row.1).bind(ip).bind(safe_agent(user_agent)).bind(now).execute(&mut *tx).await?;
        insert_audit(
            &mut tx,
            Some(row.1),
            "core",
            "auth.totp_reauth",
            "session",
            None,
            "success",
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn logout(&self, session_token: &str) -> Result<(), CoreError> {
        if session_token.is_empty() {
            return Ok(());
        }
        let now = Utc::now().naive_utc();
        sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='logout' WHERE token_hash=? AND revoked_at IS NULL")
            .bind(now).bind(token_hash(session_token).to_vec()).execute(&self.database.pool).await?;
        Ok(())
    }

    pub async fn csrf_matches(
        &self,
        session_token: &str,
        csrf_token: &str,
    ) -> Result<bool, CoreError> {
        let stored: Option<Vec<u8>> = sqlx::query_scalar(
            "SELECT csrf_hash FROM sessions WHERE token_hash=? AND revoked_at IS NULL",
        )
        .bind(token_hash(session_token).to_vec())
        .fetch_optional(&self.database.pool)
        .await?;
        let expected = token_hash(csrf_token);
        Ok(stored.is_some_and(|hash| bool::from(hash.as_slice().ct_eq(expected.as_slice()))))
    }

    pub async fn revoke_session(
        &self,
        session_token: &str,
        session_id: u64,
        user_id: u64,
    ) -> Result<(), CoreError> {
        let now = Utc::now().naive_utc();
        let current: Option<u64> = sqlx::query_scalar(
            "SELECT id FROM sessions WHERE token_hash=? AND user_id=? AND revoked_at IS NULL",
        )
        .bind(token_hash(session_token).to_vec())
        .bind(user_id)
        .fetch_optional(&self.database.pool)
        .await?;
        if current.is_none() {
            return Err(CoreError::Unauthorized);
        }
        let result = sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='user_revoked' WHERE id=? AND user_id=? AND revoked_at IS NULL")
            .bind(now).bind(session_id).bind(user_id).execute(&self.database.pool).await?;
        if result.rows_affected() == 0 {
            return Err(CoreError::Invalid);
        }
        self.audit(
            Some(user_id),
            "core",
            "session.revoke",
            "session",
            session_id.to_string(),
            "success",
        )
        .await?;
        Ok(())
    }

    pub async fn list_sessions(
        &self,
        user_id: u64,
        session_token: &str,
    ) -> Result<Vec<SessionInfo>, CoreError> {
        let current: Option<u64> = sqlx::query_scalar(
            "SELECT id FROM sessions WHERE token_hash=? AND user_id=? AND revoked_at IS NULL",
        )
        .bind(token_hash(session_token).to_vec())
        .bind(user_id)
        .fetch_optional(&self.database.pool)
        .await?;
        if current.is_none() {
            return Err(CoreError::Unauthorized);
        }
        sqlx::query_as::<_,SessionInfo>("SELECT id,user_agent AS device,ip_address,started_at,last_activity_at,(token_hash=?) AS current FROM sessions WHERE user_id=? AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at>UTC_TIMESTAMP(6)) AND (keep_logged_in=1 OR last_activity_at>UTC_TIMESTAMP(6)-INTERVAL 24 HOUR) ORDER BY started_at DESC,id DESC")
            .bind(token_hash(session_token).to_vec()).bind(user_id).fetch_all(&self.database.pool).await.map_err(Into::into)
    }

    pub async fn revoke_other_sessions(
        &self,
        user_id: u64,
        session_token: &str,
    ) -> Result<u64, CoreError> {
        let now = Utc::now().naive_utc();
        let current: Option<u64> = sqlx::query_scalar(
            "SELECT id FROM sessions WHERE token_hash=? AND user_id=? AND revoked_at IS NULL",
        )
        .bind(token_hash(session_token).to_vec())
        .bind(user_id)
        .fetch_optional(&self.database.pool)
        .await?;
        if current.is_none() {
            return Err(CoreError::Unauthorized);
        }
        let result=sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='user_revoked' WHERE user_id=? AND token_hash<>? AND revoked_at IS NULL")
            .bind(now).bind(user_id).bind(token_hash(session_token).to_vec()).execute(&self.database.pool).await?;
        self.audit(
            Some(user_id),
            "core",
            "session.revoke_others",
            "session",
            user_id.to_string(),
            "success",
        )
        .await?;
        Ok(result.rows_affected())
    }

    pub async fn list_trusted_devices(
        &self,
        user_id: u64,
    ) -> Result<Vec<TrustedDeviceInfo>, CoreError> {
        sqlx::query_as::<_,TrustedDeviceInfo>("SELECT id,device_label AS device,ip_address,created_at,last_used_at,expires_at FROM trusted_devices WHERE user_id=? AND revoked_at IS NULL AND expires_at>UTC_TIMESTAMP(6) ORDER BY last_used_at DESC,id DESC")
            .bind(user_id).fetch_all(&self.database.pool).await.map_err(Into::into)
    }

    pub async fn revoke_trusted_device(
        &self,
        user_id: u64,
        device_id: u64,
    ) -> Result<(), CoreError> {
        let now = Utc::now().naive_utc();
        let result=sqlx::query("UPDATE trusted_devices SET revoked_at=? WHERE id=? AND user_id=? AND revoked_at IS NULL")
            .bind(now).bind(device_id).bind(user_id).execute(&self.database.pool).await?;
        if result.rows_affected() == 0 {
            return Err(CoreError::Invalid);
        }
        self.audit(
            Some(user_id),
            "core",
            "device.revoke",
            "trusted_device",
            device_id.to_string(),
            "success",
        )
        .await
    }

    pub async fn security_history(
        &self,
        user_id: u64,
        page: u32,
        page_size: u32,
    ) -> Result<Vec<SecurityEventInfo>, CoreError> {
        let page = page.max(1);
        let size = page_size.clamp(1, 100);
        let offset = u64::from(page - 1)
            .checked_mul(u64::from(size))
            .ok_or(CoreError::Invalid)?;
        sqlx::query_as::<_,SecurityEventInfo>("SELECT event_type,result,ip_address,device_label AS device,created_at FROM security_events WHERE user_id=? AND created_at>=UTC_TIMESTAMP(6)-INTERVAL 30 DAY ORDER BY created_at DESC,id DESC LIMIT ? OFFSET ?")
            .bind(user_id).bind(size).bind(offset).fetch_all(&self.database.pool).await.map_err(Into::into)
    }

    async fn create_session(
        &self,
        tx: &mut Transaction<'_, MySql>,
        user_id: u64,
        ip: &str,
        agent: &str,
        keep: bool,
        now: NaiveDateTime,
        last_totp_at: NaiveDateTime,
        existing_device: Option<String>,
    ) -> Result<AuthCookies, CoreError> {
        let session_token = random_token();
        let csrf_token = random_token();
        let expires_at = None;
        // Every caller holds the user row lock through credential verification and
        // commit. Concurrent successful logins therefore cannot exceed the limit.
        sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='expired' WHERE user_id=? AND revoked_at IS NULL AND ((expires_at IS NOT NULL AND expires_at<=?) OR (keep_logged_in=0 AND last_activity_at<=?-INTERVAL 24 HOUR))")
            .bind(now).bind(user_id).bind(now).bind(now).execute(&mut **tx).await?;
        let active = sqlx::query_scalar::<_, u64>("SELECT id FROM sessions WHERE user_id=? AND revoked_at IS NULL ORDER BY started_at DESC,id DESC FOR UPDATE")
            .bind(user_id).fetch_all(&mut **tx).await?;
        // Keep the newest existing session and reserve one slot for this login.
        // started_at/id (not last_activity_at) makes eviction deterministic.
        for id in active.into_iter().skip(MAX_ACTIVE_SESSIONS - 1) {
            sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason='replaced' WHERE id=? AND user_id=? AND revoked_at IS NULL")
                .bind(now).bind(id).bind(user_id).execute(&mut **tx).await?;
        }
        sqlx::query("INSERT INTO sessions (user_id,token_hash,csrf_hash,user_agent,ip_address,keep_logged_in,started_at,last_activity_at,last_totp_at,expires_at) VALUES (?,?,?,?,?,?,?,?,?,?)")
            .bind(user_id).bind(token_hash(&session_token).to_vec()).bind(token_hash(&csrf_token).to_vec()).bind(agent).bind(ip).bind(keep).bind(now).bind(now).bind(last_totp_at).bind(expires_at)
            .execute(&mut **tx).await?;
        insert_audit(
            tx,
            Some(user_id),
            "core",
            "auth.login",
            "session",
            None,
            "success",
        )
        .await?;
        Ok(AuthCookies {
            session_token,
            csrf_token,
            device_token: existing_device.unwrap_or_default(),
            expires_at,
            keep_logged_in: keep,
        })
    }

    async fn trust_device(
        &self,
        tx: &mut Transaction<'_, MySql>,
        user_id: u64,
        prior_token: Option<&str>,
        ip: &str,
        agent: &str,
        now: NaiveDateTime,
    ) -> Result<(String, bool), CoreError> {
        let prior_hash = prior_token
            .filter(|s| !s.is_empty())
            .map(|s| token_hash(s).to_vec());
        let existing_id = if let Some(hash) = &prior_hash {
            sqlx::query_scalar::<_, u64>("SELECT id FROM trusted_devices WHERE user_id=? AND token_hash=? AND revoked_at IS NULL")
                .bind(user_id).bind(hash).fetch_optional(&mut **tx).await?
        } else {
            None
        };
        let token = if existing_id.is_some() {
            prior_token.unwrap_or_default().to_owned()
        } else {
            random_token()
        };
        if let Some(id) = existing_id {
            sqlx::query("UPDATE trusted_devices SET ip_address=?,device_label=?,last_used_at=?,last_totp_at=?,expires_at=? WHERE id=?")
                .bind(ip).bind(agent).bind(now).bind(now).bind(now + chrono::Duration::days(15)).bind(id).execute(&mut **tx).await?;
        } else {
            sqlx::query("INSERT INTO trusted_devices (user_id,token_hash,device_label,ip_address,created_at,last_used_at,last_totp_at,expires_at) VALUES (?,?,?,?,?,?,?,?)")
                .bind(user_id).bind(token_hash(&token).to_vec()).bind(agent).bind(ip).bind(now).bind(now).bind(now).bind(now + chrono::Duration::days(15)).execute(&mut **tx).await?;
        }
        Ok((token, existing_id.is_none()))
    }

    async fn notify_new_device(&self, user_id: u64) {
        let result=async {
            let email:String=sqlx::query_scalar("SELECT email FROM users WHERE id=? AND status='active'").bind(user_id).fetch_one(&self.database.pool).await?;
            self.enqueue_plain_email(user_id,&email,"Nuevo dispositivo conectado a Bastion","Se inició sesión correctamente en tu cuenta desde un dispositivo nuevo. Si no fuiste tú, contacta al Administrador del sistema y cambia tu contraseña.").await
        }.await;
        if result.is_err() {
            tracing::warn!(user_id, "could not queue new-device security notice");
        }
    }

    async fn enqueue_plain_email(
        &self,
        sender_user_id: u64,
        recipient: &str,
        subject: &str,
        body: &str,
    ) -> Result<(), CoreError> {
        let ciphertext = self.encrypt(body)?;
        let now = Utc::now().naive_utc();
        sqlx::query("INSERT INTO mail_outbox (kind,sender_user_id,recipient_email,subject,body_ciphertext,delivery_status,available_at,created_at) VALUES ('security_notice',?,?,?,?, 'pending',?,?)")
            .bind(sender_user_id).bind(recipient).bind(subject).bind(ciphertext).bind(now).bind(now).execute(&self.database.pool).await?;
        Ok(())
    }

    async fn record_password_failure(
        &self,
        tx: &mut Transaction<'_, MySql>,
        user: &AuthUser,
        ip: &str,
    ) -> Result<(), CoreError> {
        let now = Utc::now().naive_utc();
        let failures = user.failed_password_count.saturating_add(1);
        let mut level = user.lock_level;
        if failures >= 3 {
            level = level.saturating_add(1).min(7);
            let minutes = (30i64.saturating_mul(1i64 << level.saturating_sub(1))).min(1440);
            let locked_until = now + chrono::Duration::minutes(minutes);
            sqlx::query(
                "UPDATE users SET failed_password_count=0,lock_level=?,locked_until=? WHERE id=?",
            )
            .bind(level)
            .bind(locked_until)
            .bind(user.id)
            .execute(&mut **tx)
            .await?;
            let alert_due = user
                .incident_alerted_at
                .is_none_or(|last| last + chrono::Duration::hours(24) <= now);
            if alert_due {
                sqlx::query("INSERT INTO admin_notifications (recipient_user_id,kind,subject,payload_json,delivery_status,created_at) SELECT u.id,'login_lock','Bloqueo por intentos de acceso',JSON_OBJECT('affected_user_id',?,'locked_until',?), 'pending', ? FROM users u JOIN roles r ON r.id=u.role_id WHERE u.status='active' AND r.system_key='system_administrator'")
                    .bind(user.id).bind(locked_until).bind(now).execute(&mut **tx).await?;
                sqlx::query("UPDATE users SET incident_alerted_at=? WHERE id=?")
                    .bind(now)
                    .bind(user.id)
                    .execute(&mut **tx)
                    .await?;
            }
        } else {
            sqlx::query("UPDATE users SET failed_password_count=? WHERE id=?")
                .bind(failures)
                .bind(user.id)
                .execute(&mut **tx)
                .await?;
        }
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'password_login','failed',?,'',?)")
            .bind(user.id).bind(ip).bind(now).execute(&mut **tx).await?;
        Ok(())
    }

    async fn is_totp_limited(&self, user_id: u64, ip: &str) -> Result<bool, CoreError> {
        let since = Utc::now().naive_utc() - chrono::Duration::minutes(15);
        let account_block: Option<NaiveDateTime> = sqlx::query_scalar("SELECT MAX(created_at) FROM security_events WHERE user_id=? AND event_type='totp_rate_limit' AND created_at>?")
            .bind(user_id).bind(since).fetch_one(&self.database.pool).await?;
        let ip_block: Option<NaiveDateTime> = sqlx::query_scalar("SELECT MAX(created_at) FROM security_events WHERE user_id IS NULL AND event_type='totp_ip_rate_limit' AND ip_address=? AND created_at>?")
            .bind(ip).bind(since).fetch_one(&self.database.pool).await?;
        Ok(account_block.is_some() || ip_block.is_some())
    }

    async fn record_totp_failure(&self, user_id: u64, ip: &str) -> Result<(), CoreError> {
        let now = Utc::now().naive_utc();
        let since = now - chrono::Duration::minutes(15);
        let account_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM security_events WHERE user_id=? AND event_type IN ('totp_login','recovery_login','totp_reauth','totp_sensitive_action') AND result='failed' AND created_at>?")
            .bind(user_id).bind(since).fetch_one(&self.database.pool).await?;
        if account_count >= 10 {
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,'totp_rate_limit','blocked',?,'',?)")
                .bind(user_id).bind(ip).bind(now).execute(&self.database.pool).await?;
        }
        let ip_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM security_events WHERE event_type IN ('totp_login','recovery_login','totp_reauth','totp_sensitive_action') AND result='failed' AND ip_address=? AND created_at>?")
            .bind(ip).bind(since).fetch_one(&self.database.pool).await?;
        if ip_count >= 30 {
            sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (NULL,'totp_ip_rate_limit','blocked',?,'',?)")
                .bind(ip).bind(now).execute(&self.database.pool).await?;
        }
        Ok(())
    }

    fn encrypt(&self, value: &str) -> Result<Vec<u8>, CoreError> {
        let nonce = random_bytes::<12>();
        let ciphertext = self
            .cipher
            .encrypt(Nonce::from_slice(&nonce), value.as_bytes())
            .map_err(|_| CoreError::Invalid)?;
        let mut packed = nonce.to_vec();
        packed.extend(ciphertext);
        Ok(packed)
    }

    fn decrypt(&self, packed: &[u8]) -> Result<String, CoreError> {
        if packed.len() < 12 {
            return Err(CoreError::Invalid);
        }
        let (nonce, ciphertext) = packed.split_at(12);
        let plain = self
            .cipher
            .decrypt(Nonce::from_slice(nonce), ciphertext)
            .map_err(|_| CoreError::Invalid)?;
        String::from_utf8(plain).map_err(|_| CoreError::Invalid)
    }

    async fn log_security(
        &self,
        user_id: Option<u64>,
        kind: &str,
        result: &str,
        ip: &str,
        agent: String,
    ) -> Result<(), CoreError> {
        sqlx::query("INSERT INTO security_events (user_id,event_type,result,ip_address,device_label,created_at) VALUES (?,?,?,?,?,?)")
            .bind(user_id).bind(kind).bind(result).bind(ip).bind(agent).bind(Utc::now().naive_utc()).execute(&self.database.pool).await?;
        Ok(())
    }

    async fn audit(
        &self,
        actor: Option<u64>,
        module: &str,
        action: &str,
        target_type: &str,
        target_id: String,
        result: &str,
    ) -> Result<(), CoreError> {
        sqlx::query("INSERT INTO audit_events (actor_id,module_id,action,target_type,target_id,result,created_at) VALUES (?,?,?,?,?,?,?)")
            .bind(actor).bind(module).bind(action).bind(target_type).bind(target_id).bind(result).bind(Utc::now().naive_utc()).execute(&self.database.pool).await?;
        Ok(())
    }
}

async fn revoke_user_access(
    tx: &mut Transaction<'_, MySql>,
    user_id: u64,
    now: NaiveDateTime,
    reason: &str,
) -> Result<(), CoreError> {
    sqlx::query("UPDATE sessions SET revoked_at=?,revocation_reason=? WHERE user_id=? AND revoked_at IS NULL").bind(now).bind(reason).bind(user_id).execute(&mut **tx).await?;
    sqlx::query("UPDATE oauth_grants SET revoked_at=?,revocation_reason=? WHERE user_id=? AND revoked_at IS NULL").bind(now).bind(reason).bind(user_id).execute(&mut **tx).await?;
    sqlx::query("UPDATE trusted_devices SET revoked_at=? WHERE user_id=? AND revoked_at IS NULL")
        .bind(now)
        .bind(user_id)
        .execute(&mut **tx)
        .await?;
    sqlx::query("UPDATE otp_challenges SET consumed_at=? WHERE user_id=? AND consumed_at IS NULL")
        .bind(now)
        .bind(user_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn insert_audit(
    tx: &mut Transaction<'_, MySql>,
    actor: Option<u64>,
    module: &str,
    action: &str,
    target_type: &str,
    target_id: Option<String>,
    result: &str,
) -> Result<(), CoreError> {
    sqlx::query("INSERT INTO audit_events (actor_id,module_id,action,target_type,target_id,result,created_at) VALUES (?,?,?,?,?,?,?)")
        .bind(actor).bind(module).bind(action).bind(target_type).bind(target_id).bind(result).bind(Utc::now().naive_utc()).execute(&mut **tx).await?;
    Ok(())
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    OsRng.fill_bytes(&mut bytes);
    bytes
}
fn random_token() -> String {
    base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        random_bytes::<32>(),
    )
}
fn token_hash(value: &str) -> [u8; 32] {
    Sha256::digest(value.as_bytes()).into()
}
fn constant_time_text_eq(left: &str, right: &str) -> bool {
    left.as_bytes().ct_eq(right.as_bytes()).into()
}
fn hash_password(password: &str) -> Result<String, CoreError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| CoreError::Invalid)
}
fn verify_password(password: &str, encoded: &str) -> bool {
    PasswordHash::new(encoded).ok().is_some_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}
fn map_unique_conflict(error: sqlx::Error) -> CoreError {
    if let sqlx::Error::Database(db) = &error {
        if db.code().as_deref() == Some("23000") {
            return CoreError::Conflict;
        }
    }
    CoreError::Internal(error)
}
fn validate_password(password: &str) -> Result<(), CoreError> {
    if password.chars().count() < 8 || password.len() > 1024 {
        return Err(CoreError::Invalid);
    }
    Ok(())
}
fn validate_password_input(password: &str) -> Result<(), CoreError> {
    if password.len() > 1024 {
        Err(CoreError::Invalid)
    } else {
        Ok(())
    }
}
fn normalize_email(email: &str) -> Result<String, CoreError> {
    let normalized = email.trim().to_lowercase();
    if normalized.is_empty()
        || normalized.len() > 254
        || !normalized.is_ascii()
        || !normalized.contains('@')
        || normalized.chars().any(char::is_control)
    {
        return Err(CoreError::Invalid);
    }
    Ok(normalized)
}
fn safe_agent(agent: &str) -> String {
    agent
        .chars()
        .filter(|c| !c.is_control())
        .take(180)
        .collect()
}
async fn smtp_host_resolves_publicly(host: &str, port: u16) -> bool {
    if host.is_empty()
        || host.len() > 253
        || host.parse::<IpAddr>().is_ok()
        || host
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '/' | '\\' | '@' | ':'))
    {
        return false;
    }
    let resolved = tokio::time::timeout(
        Duration::from_secs(5),
        tokio::net::lookup_host((host, port)),
    )
    .await;
    let Ok(Ok(addresses)) = resolved else {
        return false;
    };
    let addresses = addresses.collect::<Vec<_>>();
    !addresses.is_empty() && addresses.iter().all(|address| is_public_ip(address.ip()))
}
fn is_public_ip(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(ip) => is_public_ipv4(ip),
        IpAddr::V6(ip) => {
            if let Some(mapped) = ip.to_ipv4_mapped() {
                return is_public_ipv4(mapped);
            }
            let octets = ip.octets();
            let global_unicast = octets[0] & 0xe0 == 0x20;
            let special_2001 = octets[0] == 0x20 && octets[1] == 0x01 && octets[2] < 0x02;
            let six_to_four = octets[0] == 0x20 && octets[1] == 0x02;
            let documentation = octets[0] == 0x3f && octets[1] == 0xff;
            global_unicast && !special_2001 && !six_to_four && !documentation
        }
    }
}
fn is_public_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(a == 0
        || a == 10
        || a == 127
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 100 && (64..=127).contains(&b))
        || (a == 192 && b == 0)
        || (a == 192 && b == 0 && c == 2)
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || a >= 224)
}
fn build_account_message(
    sender: Mailbox,
    recipient: Mailbox,
    subject: String,
    body: String,
) -> Result<Message, lettre::error::Error> {
    // singlepart adds MIME-Version; declaring UTF-8 and the transfer encoding
    // prevents clients from displaying transport escapes as part of the link.
    Message::builder()
        .from(sender)
        .to(recipient)
        .subject(subject)
        .singlepart(
            SinglePart::builder()
                .header(ContentType::TEXT_PLAIN)
                .header(ContentTransferEncoding::Base64)
                .body(body),
        )
}

fn recovery_code() -> String {
    hex::encode(random_bytes::<8>()).to_uppercase()
}
fn verify_totp(secret: &str, code: &str, last_counter: i64) -> Option<u64> {
    if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let secret = BASE32_NOPAD.decode(secret.as_bytes()).ok()?;
    let current = (Utc::now().timestamp().max(0) as u64) / 30;
    for counter in [
        current.saturating_sub(1),
        current,
        current.saturating_add(1),
    ] {
        if counter as i64 <= last_counter {
            continue;
        }
        let mut mac = <HmacSha1 as Mac>::new_from_slice(&secret).ok()?;
        mac.update(&counter.to_be_bytes());
        let digest = mac.finalize().into_bytes();
        let offset = (digest[19] & 0x0f) as usize;
        let binary = (u32::from(digest[offset] & 0x7f) << 24)
            | (u32::from(digest[offset + 1]) << 16)
            | (u32::from(digest[offset + 2]) << 8)
            | u32::from(digest[offset + 3]);
        let expected = format!("{:06}", binary % 1_000_000);
        if bool::from(expected.as_bytes().ct_eq(code.as_bytes())) {
            return Some(counter);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn malformed_invitation_links_fail_before_password_or_database_work() {
        let pool = sqlx::mysql::MySqlPoolOptions::new()
            .connect_lazy_with(sqlx::mysql::MySqlConnectOptions::new().host("127.0.0.1"));
        let core = CoreService::new(
            Database { pool },
            "synthetic-bootstrap-secret".repeat(2),
            [9; 32],
        )
        .unwrap();
        let token = random_token();
        for malformed in [
            String::new(),
            "truncated".into(),
            format!("3D{token}="),
            format!("{token}%3D"),
            format!("{token} "),
            format!("{token}="),
        ] {
            // Even an invalid password must not conceal the actionable link error.
            assert!(matches!(
                core.begin_invitation_activation(&malformed, "short").await,
                Err(CoreError::InvalidInvitationLink)
            ));
        }
    }

    #[test]
    fn account_mail_declares_mime_utf8_and_preserves_the_exact_link() {
        let token = random_token();
        let link = format!("https://app.example.test/activate?token={token}");
        let body = format!("Activa tu cuenta y configura tu autenticación.\n\n{link}");
        let message = build_account_message(
            "sender@example.test".parse().unwrap(),
            "recipient@example.test".parse().unwrap(),
            "Activación de cuenta".into(),
            body.clone(),
        )
        .unwrap();
        let wire = String::from_utf8(message.formatted()).unwrap();
        let (headers, encoded) = wire.split_once("\r\n\r\n").unwrap();
        assert!(headers.contains("MIME-Version: 1.0\r\n"));
        assert!(headers.contains("Content-Type: text/plain; charset=utf-8\r\n"));
        assert!(headers.contains("Content-Transfer-Encoding: base64"));
        let encoded = encoded.lines().collect::<String>();
        let decoded =
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded).unwrap();
        let decoded = String::from_utf8(decoded).unwrap();
        assert_eq!(decoded.replace("\r\n", "\n"), body);
        let url = url::Url::parse(decoded.lines().last().unwrap()).unwrap();
        let delivered_token = url
            .query_pairs()
            .find(|(key, _)| key == "token")
            .unwrap()
            .1
            .into_owned();
        assert_eq!(delivered_token, token);
        assert_eq!(token_hash(&delivered_token), token_hash(&token));
    }

    #[tokio::test]
    async fn mysql57_invitation_link_password_and_totp_lifecycle() {
        let Ok(url) = std::env::var("BASTION_CORE_TEST_URL") else {
            eprintln!(
                "Invitation integration test requires isolated BASTION_CORE_TEST_URL; CI supplies it."
            );
            return;
        };
        // This URL is exclusively for the disposable CI database, never MYSQL_*.
        let pool = sqlx::mysql::MySqlPoolOptions::new()
            .max_connections(3)
            .connect(&url)
            .await
            .unwrap();
        let database = Database { pool: pool.clone() };
        database.migrate().await.unwrap();
        let role_id: u64 =
            sqlx::query_scalar("SELECT id FROM roles WHERE system_key='system_administrator'")
                .fetch_one(&pool)
                .await
                .unwrap();
        let administrator =
            sqlx::query("INSERT INTO persons (full_name) VALUES ('Invitation test administrator')")
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id();
        let administrator = sqlx::query("INSERT INTO users (person_id,role_id,email,status) VALUES (?,?,'inviter@example.test','active')")
            .bind(administrator).bind(role_id).execute(&pool).await.unwrap().last_insert_id();
        let person =
            sqlx::query("INSERT INTO persons (full_name) VALUES ('Invitation test recipient')")
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id();
        let core = CoreService::new(database, "test-bootstrap-secret".repeat(2), [7; 32])
            .unwrap()
            .with_public_app_origin("https://app.example.test".into());
        assert!(matches!(
            core.create_user_with_invitation(
                administrator,
                person,
                role_id,
                "invited@@example.test"
            )
            .await,
            Err(CoreError::Invalid)
        ));
        let invalid_writes: i64 = sqlx::query_scalar("SELECT (SELECT COUNT(*) FROM users WHERE person_id=?) + (SELECT COUNT(*) FROM mail_outbox WHERE sender_user_id=?)")
            .bind(person).bind(administrator).fetch_one(&pool).await.unwrap();
        assert_eq!(invalid_writes, 0);
        let dispatch = core
            .create_user_with_invitation(administrator, person, role_id, "invited@example.test")
            .await
            .unwrap();
        let generated_password = random_token();
        let password = generated_password.as_str();

        async fn queued_token(
            core: &CoreService,
            pool: &sqlx::MySqlPool,
            user_id: u64,
        ) -> (u64, String) {
            let (id, body): (u64, Vec<u8>) = sqlx::query_as("SELECT m.account_token_id,m.body_ciphertext FROM mail_outbox m JOIN account_tokens t ON t.id=m.account_token_id WHERE t.user_id=? ORDER BY m.id DESC LIMIT 1")
                .bind(user_id).fetch_one(pool).await.unwrap();
            let body = core.decrypt(&body).unwrap();
            let link = url::Url::parse(body.lines().last().unwrap()).unwrap();
            assert_eq!(link.path(), "/activate");
            let token = link
                .query_pairs()
                .find(|(key, _)| key == "token")
                .unwrap()
                .1
                .into_owned();
            (id, token)
        }
        async fn mark_mailed(pool: &sqlx::MySqlPool, id: u64, expires: NaiveDateTime) {
            sqlx::query("UPDATE account_tokens SET mailed_at=?,expires_at=? WHERE id=?")
                .bind(Utc::now().naive_utc())
                .bind(expires)
                .bind(id)
                .execute(pool)
                .await
                .unwrap();
        }
        let (old_id, old_token) = queued_token(&core, &pool, dispatch.user.id).await;
        assert!(
            matches!(
                core.begin_invitation_activation(&old_token, password).await,
                Err(CoreError::Unauthorized)
            ),
            "Unsent links must fail"
        );
        mark_mailed(
            &pool,
            old_id,
            Utc::now().naive_utc() + chrono::Duration::hours(24),
        )
        .await;
        core.dispatch_invitation(administrator, dispatch.user.id)
            .await
            .unwrap();
        assert!(
            matches!(
                core.begin_invitation_activation(&old_token, password).await,
                Err(CoreError::Unauthorized)
            ),
            "Resending must invalidate the old link"
        );
        let (id, token) = queued_token(&core, &pool, dispatch.user.id).await;
        mark_mailed(
            &pool,
            id,
            Utc::now().naive_utc() - chrono::Duration::seconds(1),
        )
        .await;
        assert!(
            matches!(
                core.begin_invitation_activation(&token, password).await,
                Err(CoreError::Unauthorized)
            ),
            "Expired links must fail"
        );
        mark_mailed(
            &pool,
            id,
            Utc::now().naive_utc() + chrono::Duration::hours(24),
        )
        .await;
        assert!(matches!(
            core.begin_invitation_activation("truncated", password)
                .await,
            Err(CoreError::InvalidInvitationLink)
        ));
        let setup = core
            .begin_invitation_activation(&token, password)
            .await
            .expect(
                "A delivered, current link must accept the new password and return TOTP enrollment",
            );
        assert!(
            matches!(
                core.begin_invitation_activation(&token, password).await,
                Err(CoreError::Unauthorized)
            ),
            "An accepted link cannot be reused"
        );
        let (status, hash): (String, String) =
            sqlx::query_as("SELECT status,password_hash FROM users WHERE id=?")
                .bind(dispatch.user.id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(status, "totp_setup_pending");
        assert!(verify_password(password, &hash));
        let original_setup_hash = token_hash(&setup.setup_token).to_vec();
        let original_counter = Utc::now().timestamp().max(0) as u64 / 30;
        core.request_password_reset("invited@example.test", "192.0.2.51")
            .await
            .unwrap();
        let (replacement_id, replacement) = queued_token(&core, &pool, dispatch.user.id).await;
        assert_ne!(replacement_id, id);
        core.request_password_reset("invited@example.test", "192.0.2.52")
            .await
            .unwrap();
        assert_eq!(
            queued_token(&core, &pool, dispatch.user.id).await.0,
            replacement_id
        );
        let consumed: Option<NaiveDateTime> =
            sqlx::query_scalar("SELECT consumed_at FROM totp_enrollment_tokens WHERE token_hash=?")
                .bind(&original_setup_hash)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(
            consumed.is_none(),
            "Requesting a link must keep the current setup usable"
        );
        sqlx::query("UPDATE totp_enrollment_tokens SET expires_at=UTC_TIMESTAMP(6)-INTERVAL 1 SECOND WHERE token_hash=?")
            .bind(&original_setup_hash).execute(&pool).await.unwrap();
        assert!(matches!(
            core.complete_invitation_activation(
                &setup.setup_token,
                &totp_for_counter(&setup.totp_secret, original_counter)
            )
            .await,
            Err(CoreError::Unauthorized)
        ));
        mark_mailed(
            &pool,
            replacement_id,
            Utc::now().naive_utc() + chrono::Duration::hours(24),
        )
        .await;
        let setup = core
            .begin_invitation_activation(&replacement, password)
            .await
            .expect("A new link must restart interrupted TOTP enrollment");
        let consumed: Option<NaiveDateTime> =
            sqlx::query_scalar("SELECT consumed_at FROM totp_enrollment_tokens WHERE token_hash=?")
                .bind(&original_setup_hash)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(consumed.is_some());
        sqlx::query("UPDATE security_events SET created_at=UTC_TIMESTAMP(6)-INTERVAL 2 MINUTE WHERE user_id=? AND event_type='activation_link_request'")
            .bind(dispatch.user.id).execute(&pool).await.unwrap();
        core.request_password_reset("invited@example.test", "192.0.2.53")
            .await
            .unwrap();
        let (unused_id, unused) = queued_token(&core, &pool, dispatch.user.id).await;
        assert_ne!(unused_id, replacement_id);
        mark_mailed(
            &pool,
            unused_id,
            Utc::now().naive_utc() + chrono::Duration::hours(24),
        )
        .await;
        let counter = Utc::now().timestamp().max(0) as u64 / 30;
        let completed = core
            .complete_invitation_activation(
                &setup.setup_token,
                &totp_for_counter(&setup.totp_secret, counter),
            )
            .await
            .unwrap();
        assert_eq!(completed.status, "active");
        assert_eq!(completed.recovery_codes.len(), 10);
        assert!(matches!(
            core.begin_invitation_activation(&unused, password).await,
            Err(CoreError::Unauthorized)
        ));
        core.request_password_reset("invited@example.test", "192.0.2.51")
            .await
            .unwrap();
        let reset_kind: String = sqlx::query_scalar(
            "SELECT token_type FROM account_tokens WHERE user_id=? ORDER BY id DESC LIMIT 1",
        )
        .bind(dispatch.user.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(reset_kind, "password_reset");
        assert!(matches!(
            core.complete_invitation_activation(
                &setup.setup_token,
                &totp_for_counter(&setup.totp_secret, counter)
            )
            .await,
            Err(CoreError::Unauthorized)
        ));

        // Exercise the actual login/catalog sequence for both integrated and custom roles.
        let ip = "192.0.2.50";
        let challenge = match core
            .start_login(
                "invited@example.test",
                password,
                ip,
                "Login regression",
                false,
                None,
            )
            .await
            .expect("An activated account must accept its password")
        {
            LoginStart::TotpRequired { challenge_token } => challenge_token,
            LoginStart::Authenticated(_) => panic!("A new device must require TOTP"),
        };
        let cookies = core
            .verify_login_totp(
                &challenge,
                &totp_for_counter(&setup.totp_secret, counter + 1),
                None,
            )
            .await
            .expect("Valid TOTP must complete login");
        assert_eq!(
            core.current_user(&cookies.session_token).await.unwrap().id,
            dispatch.user.id
        );
        assert!(
            core.access_catalog(&cookies.session_token)
                .await
                .unwrap()
                .is_system_administrator
        );

        let admin = core.admin();
        let custom_role = admin
            .create_role(administrator, "Login regression sales", None)
            .await
            .unwrap();
        admin
            .update_user(
                administrator,
                dispatch.user.id,
                None,
                Some(custom_role.id),
                None,
            )
            .await
            .unwrap();
        let access = core
            .access_catalog(&cookies.session_token)
            .await
            .expect("A custom role with SQL NULL system_key must load its access catalog");
        assert!(!access.is_system_administrator);
        assert!(access.modules.is_empty());
        assert!(access.permissions.is_empty());
        assert!(matches!(
            admin.list_roles(dispatch.user.id).await,
            Err(CoreError::Forbidden)
        ));

        let returning = match core
            .start_login(
                "invited@example.test",
                password,
                ip,
                "Login regression",
                true,
                Some(&cookies.device_token),
            )
            .await
            .unwrap()
        {
            LoginStart::Authenticated(cookies) => cookies,
            LoginStart::TotpRequired { .. } => {
                panic!("The same recently trusted device/IP must be recognized")
            }
        };
        assert_eq!(
            core.current_user(&returning.session_token)
                .await
                .unwrap()
                .id,
            dispatch.user.id
        );
        assert!(
            !core
                .access_catalog(&returning.session_token)
                .await
                .unwrap()
                .is_system_administrator
        );
        assert!(core.authenticate(&cookies.session_token).await.is_ok());
        assert_eq!(
            core.list_sessions(dispatch.user.id, &returning.session_token)
                .await
                .unwrap()
                .len(),
            2
        );
        admin
            .update_role(
                administrator,
                custom_role.id,
                None,
                None,
                Some(vec![crate::RolePermissionInput {
                    module_id: "core".into(),
                    scope_key: "personas".into(),
                    capability: "ver".into(),
                }]),
            )
            .await
            .unwrap();
        let access = core.access_catalog(&returning.session_token).await.unwrap();
        assert!(!access.is_system_administrator);
        assert_eq!(access.permissions.len(), 1);
        assert_eq!(access.permissions[0].capability, "ver");
        assert_eq!(access.permissions[0].scope_key, "personas");
        let last_counter = Utc::now().timestamp().max(0) as u64 / 30;
        sqlx::query("UPDATE users SET last_totp_counter=? WHERE id=?")
            .bind(last_counter.saturating_sub(1) as i64)
            .bind(dispatch.user.id)
            .execute(&pool)
            .await
            .unwrap();
        let rotation = core
            .begin_totp_change(
                &returning.session_token,
                password,
                &totp_for_counter(&setup.totp_secret, last_counter),
                ip,
                "Rotation regression",
            )
            .await
            .unwrap();
        assert_ne!(rotation.totp_secret, setup.totp_secret);
        assert!(core.current_user(&returning.session_token).await.is_ok());
        assert!(matches!(
            core.complete_totp_change(
                &cookies.session_token,
                &rotation.setup_token,
                &totp_for_counter(&rotation.totp_secret, last_counter),
                ip,
                "Rotation regression"
            )
            .await,
            Err(CoreError::Conflict)
        ));
        let result = core
            .complete_totp_change(
                &returning.session_token,
                &rotation.setup_token,
                &totp_for_counter(&rotation.totp_secret, last_counter),
                ip,
                "Rotation regression",
            )
            .await
            .unwrap();
        assert_eq!(result.recovery_codes.len(), 10);
        assert!(core.current_user(&returning.session_token).await.is_err());
        assert!(core.current_user(&cookies.session_token).await.is_err());
        let devices = core.list_trusted_devices(dispatch.user.id).await.unwrap();
        assert!(devices.is_empty());
        let old_code = &completed.recovery_codes[0];
        let challenge = match core
            .start_login(
                "invited@example.test",
                password,
                ip,
                "Rotation regression",
                false,
                Some(&returning.device_token),
            )
            .await
            .unwrap()
        {
            LoginStart::TotpRequired { challenge_token } => challenge_token,
            LoginStart::Authenticated(_) => panic!("The former trusted device must be revoked"),
        };
        assert!(matches!(
            core.verify_login_recovery_code(&challenge, old_code, None)
                .await,
            Err(CoreError::Unauthorized)
        ));
        let rotated = core
            .verify_login_recovery_code(&challenge, &result.recovery_codes[0], None)
            .await
            .unwrap();
        assert_eq!(
            core.current_user(&rotated.session_token).await.unwrap().id,
            dispatch.user.id
        );
        let second_rotated = match core
            .start_login(
                "invited@example.test",
                password,
                ip,
                "Second device",
                true,
                Some(&rotated.device_token),
            )
            .await
            .unwrap()
        {
            LoginStart::Authenticated(cookies) => cookies,
            _ => panic!("recently verified device must be recognized"),
        };
        assert!(core.authenticate(&rotated.session_token).await.is_ok());
        assert!(
            core.authenticate(&second_rotated.session_token)
                .await
                .is_ok()
        );
        admin
            .update_user(administrator, dispatch.user.id, None, None, Some(false))
            .await
            .expect("An administrator must be able to disable a custom-role account");
        assert!(matches!(
            core.authenticate(&rotated.session_token).await,
            Err(CoreError::Unauthorized)
        ));
        assert!(
            core.authenticate(&second_rotated.session_token)
                .await
                .is_err()
        );
        // Deactivation revokes every recovery generation and outstanding account
        // token, not just browser cookies. Reactivation must start a fresh setup.
        let remaining: i64 = sqlx::query_scalar("SELECT (SELECT COUNT(*) FROM totp_recovery_codes WHERE user_id=? AND consumed_at IS NULL)+(SELECT COUNT(*) FROM account_tokens WHERE user_id=? AND consumed_at IS NULL)+(SELECT COUNT(*) FROM totp_enrollment_tokens WHERE user_id=? AND consumed_at IS NULL)")
            .bind(dispatch.user.id).bind(dispatch.user.id).bind(dispatch.user.id).fetch_one(&pool).await.unwrap();
        assert_eq!(remaining, 0);
        admin
            .update_user(administrator, dispatch.user.id, None, None, Some(true))
            .await
            .unwrap();
        assert!(matches!(
            core.begin_invitation_activation(&unused, password).await,
            Err(CoreError::Unauthorized)
        ));
        core.dispatch_invitation(administrator, dispatch.user.id)
            .await
            .unwrap();
        let (reactivation_id, reactivation_token) =
            queued_token(&core, &pool, dispatch.user.id).await;
        mark_mailed(
            &pool,
            reactivation_id,
            Utc::now().naive_utc() + chrono::Duration::hours(24),
        )
        .await;
        let reactivation = core
            .begin_invitation_activation(&reactivation_token, password)
            .await
            .unwrap();
        // Model an older release that left a code live while the account was pending.
        sqlx::query(
            "UPDATE totp_recovery_codes SET consumed_at=NULL WHERE user_id=? AND code_hash=?",
        )
        .bind(dispatch.user.id)
        .bind(token_hash(&result.recovery_codes[1]).to_vec())
        .execute(&pool)
        .await
        .unwrap();
        let refreshed = core
            .complete_invitation_activation(
                &reactivation.setup_token,
                &totp_for_counter(
                    &reactivation.totp_secret,
                    Utc::now().timestamp().max(0) as u64 / 30,
                ),
            )
            .await
            .unwrap();
        let active_codes: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM totp_recovery_codes WHERE user_id=? AND consumed_at IS NULL",
        )
        .bind(dispatch.user.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(active_codes, 10);
        let challenge = match core
            .start_login(
                "invited@example.test",
                password,
                ip,
                "Reactivation regression",
                false,
                Some(&rotated.device_token),
            )
            .await
            .unwrap()
        {
            LoginStart::TotpRequired { challenge_token } => challenge_token,
            _ => panic!("A reactivated account must not trust the former device"),
        };
        assert!(matches!(
            core.verify_login_recovery_code(&challenge, &result.recovery_codes[1], None)
                .await,
            Err(CoreError::Unauthorized)
        ));
        let refreshed_session = core
            .verify_login_recovery_code(&challenge, &refreshed.recovery_codes[0], None)
            .await
            .unwrap();
        assert_eq!(
            core.authenticate(&refreshed_session.session_token)
                .await
                .unwrap()
                .id,
            dispatch.user.id
        );
    }

    #[tokio::test]
    async fn mysql57_bootstrap_recovery_uses_only_its_own_configured_smtp() {
        let Ok(url) = std::env::var("BASTION_CORE_TEST_URL") else {
            return;
        };
        let pool = sqlx::mysql::MySqlPoolOptions::new()
            .max_connections(3)
            .connect(&url)
            .await
            .unwrap();
        let database = Database { pool: pool.clone() };
        database.migrate().await.unwrap();
        let role: u64 =
            sqlx::query_scalar("SELECT id FROM roles WHERE system_key='system_administrator'")
                .fetch_one(&pool)
                .await
                .unwrap();
        let person =
            sqlx::query("INSERT INTO persons (full_name) VALUES ('Bootstrap recovery fixture')")
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id();
        let user = sqlx::query("INSERT INTO users (person_id,role_id,email,status,created_by) VALUES (?,?,'bootstrap-recovery@example.test','active',NULL)").bind(person).bind(role).execute(&pool).await.unwrap().last_insert_id();
        let core = CoreService::new(database, "test-bootstrap-secret".repeat(2), [8; 32]).unwrap();
        core.request_password_reset("bootstrap-recovery@example.test", "192.0.2.74")
            .await
            .unwrap();
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mail_outbox WHERE recipient_email='bootstrap-recovery@example.test'").fetch_one(&pool).await.unwrap();
        assert_eq!(
            count, 0,
            "No fallback to another administrator without own SMTP"
        );
        sqlx::query("INSERT INTO user_smtp_credentials (user_id,smtp_email,password_ciphertext) VALUES (?,'own-smtp@example.test',?)").bind(user).bind(core.encrypt("synthetic password").unwrap()).execute(&pool).await.unwrap();
        core.request_password_reset("bootstrap-recovery@example.test", "192.0.2.74")
            .await
            .unwrap();
        let (sender,kind,recipient):(u64,String,String) = sqlx::query_as("SELECT sender_user_id,kind,recipient_email FROM mail_outbox WHERE recipient_email='bootstrap-recovery@example.test'").fetch_one(&pool).await.unwrap();
        assert_eq!(sender, user);
        assert_eq!(kind, "password_reset");
        assert_eq!(recipient, "bootstrap-recovery@example.test");
        let role = core
            .admin()
            .create_role(user, "Bootstrap recovery nonadministrator", None)
            .await
            .unwrap();
        sqlx::query("UPDATE users SET role_id=? WHERE id=?")
            .bind(role.id)
            .bind(user)
            .execute(&pool)
            .await
            .unwrap();
        core.request_password_reset("bootstrap-recovery@example.test", "192.0.2.74")
            .await
            .unwrap();
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM mail_outbox WHERE recipient_email='bootstrap-recovery@example.test'").fetch_one(&pool).await.unwrap();
        assert_eq!(
            count, 1,
            "A creatorless nonadministrator cannot select itself as a sender"
        );
    }

    #[test]
    fn rejects_passwords_below_eight_characters_and_accepts_passphrases() {
        assert!(validate_password("short7").is_err());
        assert!(validate_password("a long passphrase with unicode ñ").is_ok());
        assert!(validate_password(&"x".repeat(1025)).is_err());
    }

    #[test]
    fn hashes_are_one_way_and_verification_uses_argon2() {
        let hash = hash_password("correct horse battery staple").expect("hash password");
        assert!(verify_password("correct horse battery staple", &hash));
        assert!(!verify_password("wrong password", &hash));
        assert!(!hash.contains("correct horse"));
    }

    #[test]
    fn recovery_and_session_tokens_are_unpredictable_and_hashed() {
        let a = random_token();
        let b = random_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert_ne!(token_hash(&a), token_hash(&b));
        assert_eq!(recovery_code().len(), 16);
    }

    #[test]
    fn totp_is_single_use_by_counter() {
        let secret = BASE32_NOPAD.encode(b"12345678901234567890");
        let counter = (Utc::now().timestamp().max(0) as u64 / 30) + 1;
        let code = totp_for_counter(&secret, counter);
        assert_eq!(verify_totp(&secret, &code, -1), Some(counter));
        assert_eq!(verify_totp(&secret, &code, counter as i64), None);
    }

    #[test]
    fn smtp_ip_filter_rejects_local_and_documentation_ranges() {
        assert!(!is_public_ip("127.0.0.1".parse().unwrap()));
        assert!(!is_public_ip("10.1.2.3".parse().unwrap()));
        assert!(!is_public_ip("192.0.2.10".parse().unwrap()));
        assert!(!is_public_ip("::1".parse().unwrap()));
        assert!(is_public_ip("8.8.8.8".parse().unwrap()));
    }
}

#[cfg(test)]
fn totp_for_counter(secret: &str, counter: u64) -> String {
    let secret = BASE32_NOPAD
        .decode(secret.as_bytes())
        .expect("base32 secret");
    let mut mac = <HmacSha1 as Mac>::new_from_slice(&secret).expect("hmac key");
    mac.update(&counter.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = (digest[19] & 0x0f) as usize;
    let binary = (u32::from(digest[offset] & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);
    format!("{:06}", binary % 1_000_000)
}
