use super::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct SmtpSettingsInput {
    pub host: String,
    pub port: u16,
    pub tls_mode: String,
}

impl SmtpSettingsInput {
    fn validate(&self) -> Result<(), CoreError> {
        validate_core_setting("smtp.host", &serde_json::json!(self.host))?;
        if !matches!(
            (self.port, self.tls_mode.as_str()),
            (465, "implicit_tls") | (587, "starttls_required")
        ) {
            return Err(CoreError::Invalid);
        }
        Ok(())
    }
}

impl CoreAdmin {
    async fn lock_smtp_settings(
        &self,
        tx: &mut Transaction<'_, MySql>,
        actor: u64,
    ) -> Result<(), CoreError> {
        self.require_system_administrator_in_transaction(tx, actor)
            .await?;
        // One existing row serializes complete and legacy writes, including
        // initial setup where none of the individual settings exist yet.
        sqlx::query_scalar::<_, String>(
            "SELECT module_id FROM module_registry WHERE module_id='core' FOR UPDATE",
        )
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(CoreError::Conflict)?;
        Ok(())
    }

    async fn write_smtp_settings(
        tx: &mut Transaction<'_, MySql>,
        actor: u64,
        input: SmtpSettingsInput,
    ) -> Result<(), CoreError> {
        input.validate()?;
        for (key, value) in [
            ("smtp.host", serde_json::json!(input.host)),
            ("smtp.port", serde_json::json!(input.port)),
            ("smtp.tls_mode", serde_json::json!(input.tls_mode)),
        ] {
            sqlx::query("INSERT INTO settings (lookup_hash,module_id,scope_key,setting_key,schema_version,value_json,updated_by) VALUES (?,'core','global',?,1,CAST(? AS JSON),?) ON DUPLICATE KEY UPDATE value_json=VALUES(value_json),schema_version=VALUES(schema_version),updated_by=VALUES(updated_by)")
                .bind(hash_key(&format!("core\0global\0{key}"))).bind(key).bind(value.to_string()).bind(actor).execute(&mut **tx).await?;
        }
        audit_tx(
            tx,
            Some(actor),
            "core",
            "settings.smtp.update",
            "setting",
            Some("smtp".into()),
        )
        .await
    }

    pub async fn set_smtp_settings(
        &self,
        actor: u64,
        input: SmtpSettingsInput,
    ) -> Result<(), CoreError> {
        self.require_admin(actor).await?;
        input.validate()?;
        let mut tx = self.database.pool.begin().await?;
        self.lock_smtp_settings(&mut tx, actor).await?;
        Self::write_smtp_settings(&mut tx, actor, input).await?;
        tx.commit().await?;
        Ok(())
    }

    pub(super) async fn set_smtp_field(
        &self,
        actor: u64,
        key: &str,
        value: serde_json::Value,
    ) -> Result<(), CoreError> {
        let mut tx = self.database.pool.begin().await?;
        self.lock_smtp_settings(&mut tx, actor).await?;
        Self::patch_smtp_field(&mut tx, actor, key, value).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn patch_smtp_field(
        tx: &mut Transaction<'_, MySql>,
        actor: u64,
        key: &str,
        value: serde_json::Value,
    ) -> Result<(), CoreError> {
        // Use a current read even if authorization established an older repeatable-read snapshot.
        let rows: Vec<(String, serde_json::Value)> = sqlx::query_as("SELECT setting_key,value_json FROM settings WHERE module_id='core' AND scope_key='global' AND setting_key IN ('smtp.host','smtp.port','smtp.tls_mode') FOR UPDATE")
            .fetch_all(&mut **tx).await?;
        let mut fields = rows
            .into_iter()
            .map(|(key, value)| (key.trim_start_matches("smtp.").to_owned(), value))
            .collect::<serde_json::Map<_, _>>();
        fields.insert(key.trim_start_matches("smtp.").to_owned(), value);
        let input = serde_json::from_value(serde_json::Value::Object(fields))
            .map_err(|_| CoreError::Invalid)?;
        Self::write_smtp_settings(tx, actor, input).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mysql57_smtp_settings_commit_a_complete_pair_and_reject_partial_invalid_updates() {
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
            sqlx::query("INSERT INTO persons (full_name) VALUES ('SMTP settings fixture')")
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id();
        let user = sqlx::query("INSERT INTO users (person_id,role_id,email,status) VALUES (?,?,'smtp-settings@example.test','active')").bind(person).bind(role).execute(&pool).await.unwrap().last_insert_id();
        let admin = CoreAdmin::new(database, false);
        let input = SmtpSettingsInput {
            host: "mail.example.test".into(),
            port: 465,
            tls_mode: "implicit_tls".into(),
        };
        assert!(matches!(
            admin.set_smtp_settings(0, input.clone()).await,
            Err(CoreError::Forbidden)
        ));
        admin.set_smtp_settings(user, input.clone()).await.unwrap();
        let snapshot = || {
            sqlx::query_as::<_,(String,serde_json::Value)>("SELECT setting_key,value_json FROM settings WHERE module_id='core' AND scope_key='global' AND setting_key IN ('smtp.host','smtp.port','smtp.tls_mode') ORDER BY setting_key").fetch_all(&pool)
        };
        let before = snapshot().await.unwrap();
        let invalid = SmtpSettingsInput {
            host: "must-not-be-saved.example.test".into(),
            port: 587,
            ..input.clone()
        };
        assert!(matches!(
            admin.set_smtp_settings(user, invalid).await,
            Err(CoreError::Invalid)
        ));
        assert!(matches!(
            admin
                .set_core_setting(user, "smtp.port", serde_json::json!(587))
                .await,
            Err(CoreError::Invalid)
        ));
        assert!(matches!(
            admin
                .set_core_setting(
                    user,
                    "smtp.tls_mode",
                    serde_json::json!("starttls_required")
                )
                .await,
            Err(CoreError::Invalid)
        ));
        assert_eq!(
            snapshot().await.unwrap(),
            before,
            "Rejected writes must not partially change the SMTP block"
        );
        let next = SmtpSettingsInput {
            host: "submission.example.test".into(),
            port: 587,
            tls_mode: "starttls_required".into(),
        };
        admin.set_smtp_settings(user, next).await.unwrap();
        let saved: std::collections::BTreeMap<_, _> =
            snapshot().await.unwrap().into_iter().collect();
        assert_eq!(
            saved["smtp.host"],
            serde_json::json!("submission.example.test")
        );
        assert_eq!(saved["smtp.port"], serde_json::json!(587));
        assert_eq!(
            saved["smtp.tls_mode"],
            serde_json::json!("starttls_required")
        );
        // Establish the legacy writer's snapshot before another complete write,
        // reproducing authorization followed by waiting for the settings lock.
        let mut stale = pool.begin().await.unwrap();
        admin
            .require_system_administrator_in_transaction(&mut stale, user)
            .await
            .unwrap();
        admin.set_smtp_settings(user, input.clone()).await.unwrap();
        admin.lock_smtp_settings(&mut stale, user).await.unwrap();
        CoreAdmin::patch_smtp_field(
            &mut stale,
            user,
            "smtp.host",
            serde_json::json!("current-read.example.test"),
        )
        .await
        .unwrap();
        stale.commit().await.unwrap();
        let current: std::collections::BTreeMap<_, _> =
            snapshot().await.unwrap().into_iter().collect();
        assert_eq!(
            current["smtp.host"],
            serde_json::json!("current-read.example.test")
        );
        assert_eq!(
            current["smtp.port"],
            serde_json::json!(465),
            "A legacy patch must preserve the latest committed pair instead of its old snapshot"
        );
        assert_eq!(current["smtp.tls_mode"], serde_json::json!("implicit_tls"));
        let audits: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_events WHERE actor_id=? AND action='settings.smtp.update'",
        )
        .bind(user)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(audits, 4, "One audit event per accepted complete block");
        admin
            .set_core_setting(
                user,
                "smtp.host",
                serde_json::json!("new-host.example.test"),
            )
            .await
            .unwrap();
        let saved: std::collections::BTreeMap<_, _> =
            snapshot().await.unwrap().into_iter().collect();
        assert_eq!(
            saved["smtp.host"],
            serde_json::json!("new-host.example.test")
        );
        assert_eq!(saved["smtp.port"], serde_json::json!(465));
        assert_eq!(saved["smtp.tls_mode"], serde_json::json!("implicit_tls"));
    }

    #[test]
    fn smtp_transport_requires_an_explicit_matching_port_and_tls_mode() {
        for (port, tls_mode, valid) in [
            (465, "implicit_tls", true),
            (587, "starttls_required", true),
            (465, "starttls_required", false),
            (587, "implicit_tls", false),
            (25, "starttls_required", false),
        ] {
            assert_eq!(
                SmtpSettingsInput {
                    host: "smtp.example.test".into(),
                    port,
                    tls_mode: tls_mode.into()
                }
                .validate()
                .is_ok(),
                valid
            );
        }
        assert!(
            SmtpSettingsInput {
                host: "smtp.example.test\r\nInjected".into(),
                port: 465,
                tls_mode: "implicit_tls".into()
            }
            .validate()
            .is_err()
        );
    }
}
