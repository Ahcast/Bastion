use crate::*;
use bastion_colaboracion::{CollaborationService, PublishedForm};
use bastion_core::{CoreAdmin, CoreError, Database, DocumentService};
use sha2::{Digest, Sha256};
use sqlx::{MySql, Transaction};

#[derive(Clone)]
pub struct TenderService {
    pub(crate) database: Database,
    pub(crate) admin: CoreAdmin,
    pub(crate) library: CollaborationService,
    pub(crate) storage: DocumentService,
}
impl TenderService {
    pub fn new(database: Database, admin: CoreAdmin) -> Self {
        Self::with_storage(database, admin, DocumentService::from_environment())
    }
    pub fn with_storage(database: Database, admin: CoreAdmin, storage: DocumentService) -> Self {
        Self {
            library: CollaborationService::with_storage(
                database.clone(),
                admin.clone(),
                storage.clone(),
            ),
            database,
            admin,
            storage,
        }
    }
    pub async fn migrate(database: &Database) -> Result<(), CoreError> {
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.dangerous_set_table_name("_licitaciones_migrations");
        migrator
            .run(database.pool())
            .await
            .map_err(CoreError::Migration)
    }
    pub async fn synchronize_release(&self, allowed: bool) -> Result<bool, CoreError> {
        let exists:i64=sqlx::query_scalar("SELECT COUNT(*) FROM information_schema.tables WHERE table_schema=DATABASE() AND table_name='_licitaciones_migrations'").fetch_one(self.database.pool()).await?;
        let ready = if exists > 0 {
            let applied: Vec<(i64, bool, Vec<u8>)> =
                sqlx::query_as("SELECT version,success,checksum FROM _licitaciones_migrations")
                    .fetch_all(self.database.pool())
                    .await?;
            let expected = sqlx::migrate!("./migrations");
            applied.len() == expected.iter().count()
                && expected.iter().all(|m| {
                    applied.iter().any(|(v, ok, hash)| {
                        *v == m.version && *ok && hash.as_slice() == m.checksum.as_ref()
                    })
                })
        } else {
            false
        };
        sqlx::query("INSERT INTO module_registry (module_id,display_name,included_in_release,environment_allowed,enabled) VALUES ('licitaciones','Licitaciones',1,?,0) ON DUPLICATE KEY UPDATE included_in_release=1,environment_allowed=VALUES(environment_allowed)")
            .bind(allowed && ready).execute(self.database.pool()).await?;
        Ok(ready)
    }
    pub(crate) async fn begin(
        &self,
        actor: u64,
        capability: &str,
    ) -> Result<Transaction<'_, MySql>, CoreError> {
        let mut tx = self.database.pool().begin().await?;
        CoreAdmin::lock_enabled_module(&mut tx, "licitaciones", capability != "ver").await?;
        self.admin
            .authorize_in_transaction(&mut tx, actor, "licitaciones", "expedientes", capability)
            .await?;
        Ok(tx)
    }
    pub async fn check_access(&self, actor: u64, capability: &str) -> Result<(), CoreError> {
        self.admin
            .authorize_enabled_module(actor, "licitaciones", "expedientes", capability)
            .await
    }
    pub async fn consume_request(&self, actor: u64) -> Result<(), CoreError> {
        let mut tx = self.database.pool().begin().await?;
        sqlx::query("INSERT INTO licitaciones_actor_limits (actor_id,window_start,requests) VALUES (?,UTC_TIMESTAMP(6),1) ON DUPLICATE KEY UPDATE requests=IF(window_start<=UTC_TIMESTAMP(6)-INTERVAL 1 MINUTE,1,requests+1),window_start=IF(window_start<=UTC_TIMESTAMP(6)-INTERVAL 1 MINUTE,UTC_TIMESTAMP(6),window_start)")
            .bind(actor).execute(&mut *tx).await?;
        let count: u32 =
            sqlx::query_scalar("SELECT requests FROM licitaciones_actor_limits WHERE actor_id=?")
                .bind(actor)
                .fetch_one(&mut *tx)
                .await?;
        tx.commit().await?;
        if count > 120 {
            return Err(CoreError::Locked);
        }
        Ok(())
    }
    pub async fn list(&self, actor: u64, filter: &PageQuery) -> Result<ExpedientPage, CoreError> {
        let (page, size) = filter.bounds()?;
        let mut tx = self.begin(actor, "ver").await?;
        let mut items:Vec<ExpedientSummary>=sqlx::query_as("SELECT id,name,version,state FROM licitaciones_expedientes WHERE deleted_at IS NULL ORDER BY id DESC LIMIT ? OFFSET ?")
            .bind(size+1).bind((page-1)*size).fetch_all(&mut *tx).await?;
        let has_more = items.len() > size as usize;
        items.truncate(size as usize);
        tx.commit().await?;
        Ok(ExpedientPage {
            items,
            page,
            page_size: size,
            has_more,
        })
    }
    pub async fn detail(&self, actor: u64, id: u64) -> Result<Expedient, CoreError> {
        let mut tx = self.begin(actor, "ver").await?;
        let result = load(&mut tx, id).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn create(&self, actor: u64, key: &str) -> Result<Expedient, CoreError> {
        let key = key_hash(key)?;
        let hash = Sha256::digest(b"create-empty-expedient-v1").to_vec();
        let mut tx = self.begin(actor, "editar").await?;
        if let Some(result) = receipt(&mut tx, actor, &key, &hash).await? {
            tx.commit().await?;
            return Ok(result);
        }
        let id = sqlx::query(
            "INSERT INTO licitaciones_expedientes (created_by,updated_by,price_columns_json) VALUES (?,?,?)",
        )
        .bind(actor)
        .bind(actor)
        .bind(serde_json::to_value(crate::price_columns::basic_columns()).map_err(|_| CoreError::Invalid)?)
        .execute(&mut *tx)
        .await?
        .last_insert_id();
        let result = load(&mut tx, id).await?;
        save_receipt(&mut tx, actor, &key, &hash, &result).await?;
        event(&mut tx, actor, "expedient.create", id, 1).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn rename(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        input: NameInput,
    ) -> Result<Expedient, CoreError> {
        let name = input.normalize()?;
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        if current.name == name {
            tx.commit().await?;
            return Ok(current);
        }
        sqlx::query("UPDATE licitaciones_expedientes SET name=? WHERE id=?")
            .bind(name)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        bump(&mut tx, actor, id, expected).await?;
        let result = load(&mut tx, id).await?;
        event(&mut tx, actor, "expedient.rename", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn copy_form(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        key: &str,
        input: CopyFormInput,
    ) -> Result<Expedient, CoreError> {
        if input.source_id == 0 || input.revision == 0 {
            return Err(CoreError::Invalid);
        }
        let key = key_hash(key)?;
        // Expected version is a precondition, not part of the idempotent command identity.
        let hash = Sha256::digest(
            serde_json::to_vec(&("copy", id, &input)).map_err(|_| CoreError::Invalid)?,
        )
        .to_vec();
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        if let Some(result) = receipt(&mut tx, actor, &key, &hash).await? {
            tx.commit().await?;
            return Ok(result);
        }
        editable(&current, expected)?;
        if current.forms.len() >= 100 {
            return Err(CoreError::Invalid);
        }
        let source = self
            .library
            .form_snapshot_in_transaction(&mut tx, actor, input.source_id, input.revision)
            .await?;
        sqlx::query("INSERT INTO licitaciones_formularios (expediente_id,source_json,values_json) VALUES (?,?,'{}')")
            .bind(id).bind(serde_json::to_value(source).map_err(|_|CoreError::Invalid)?).execute(&mut *tx).await?;
        bump(&mut tx, actor, id, expected).await?;
        let result = load(&mut tx, id).await?;
        save_receipt(&mut tx, actor, &key, &hash, &result).await?;
        event(&mut tx, actor, "form.copy", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn remove_form(
        &self,
        actor: u64,
        id: u64,
        copy_id: u64,
        expected: u64,
    ) -> Result<Expedient, CoreError> {
        let mut tx = self.begin(actor, "eliminar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        let removed =
            sqlx::query("DELETE FROM licitaciones_formularios WHERE expediente_id=? AND id=?")
                .bind(id)
                .bind(copy_id)
                .execute(&mut *tx)
                .await?;
        if removed.rows_affected() != 1 {
            return Err(CoreError::NotFound);
        }
        bump(&mut tx, actor, id, expected).await?;
        let result = load(&mut tx, id).await?;
        event(&mut tx, actor, "form.remove", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn save_values(
        &self,
        actor: u64,
        id: u64,
        copy_id: u64,
        expected: u64,
        input: ValuesInput,
    ) -> Result<Expedient, CoreError> {
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        let copy = current
            .forms
            .iter()
            .find(|c| c.id == copy_id)
            .ok_or(CoreError::NotFound)?;
        copy.source.definition.validate_values(&input.values)?;
        let mut variables = current.variables.clone();
        for field in &copy.source.definition.variables {
            let value = input.values.get(&field.key).cloned();
            if let Some(existing) = variables.iter_mut().find(|v| v.key == field.key) {
                if existing.kind != field.kind {
                    return Err(CoreError::Conflict);
                }
                existing.value = value;
            } else {
                variables.push(GlobalVariable {
                    key: field.key.clone(),
                    label: field.label.clone(),
                    kind: field.kind,
                    value,
                });
            }
        }
        crate::lots::reconcile(&mut tx, id, &current.variables, &variables, false).await?;
        let validated = GlobalVariablesInput {
            variables: variables.clone(),
        };
        validated.validate()?;
        validated.validate_form_config()?;
        sqlx::query("UPDATE licitaciones_expedientes SET variables_json=? WHERE id=?")
            .bind(serde_json::to_value(&variables).map_err(|_| CoreError::Invalid)?)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        bump(&mut tx, actor, id, expected).await?;
        let result = load(&mut tx, id).await?;
        event(&mut tx, actor, "form.values", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn save_global_variables(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        input: GlobalVariablesInput,
        confirm_discard: bool,
    ) -> Result<Expedient, CoreError> {
        input.validate()?;
        input.validate_form_config()?;
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        crate::lots::reconcile(
            &mut tx,
            id,
            &current.variables,
            &input.variables,
            confirm_discard,
        )
        .await?;
        sqlx::query("UPDATE licitaciones_expedientes SET variables_json=? WHERE id=?")
            .bind(serde_json::to_value(input.variables).map_err(|_| CoreError::Invalid)?)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        bump(&mut tx, actor, id, expected).await?;
        let result = load(&mut tx, id).await?;
        event(&mut tx, actor, "expedient.variables", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn installed_forms(&self, actor: u64) -> Result<Vec<InstalledForm>, CoreError> {
        let mut tx = self.begin(actor, "ver").await?;
        let result = sqlx::query_as::<_, InstalledForm>(
            "SELECT form_key,enabled FROM licitaciones_formularios_instalados ORDER BY form_key",
        )
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn set_installed_form(
        &self,
        actor: u64,
        key: &str,
        enabled: bool,
    ) -> Result<(), CoreError> {
        if !matches!(key, "integridad" | "oferente") {
            return Err(CoreError::Invalid);
        }
        let mut tx = self.begin(actor, "editar").await?;
        self.admin
            .require_system_administrator_in_transaction(&mut tx, actor)
            .await?;
        let existing: Option<bool> = sqlx::query_scalar(
            "SELECT enabled FROM licitaciones_formularios_instalados WHERE form_key=? FOR UPDATE",
        )
        .bind(key)
        .fetch_optional(&mut *tx)
        .await?;
        if existing.ok_or(CoreError::NotFound)? != enabled {
            sqlx::query(
                "UPDATE licitaciones_formularios_instalados SET enabled=? WHERE form_key=?",
            )
            .bind(enabled)
            .bind(key)
            .execute(&mut *tx)
            .await?;
            CoreAdmin::record_domain_event(
                &mut tx,
                actor,
                "licitaciones",
                "form.installed.configure",
                key,
                serde_json::json!({"enabled":enabled}),
            )
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }
    pub async fn delete_published_template(
        &self,
        actor: u64,
        id: u64,
        revision: u64,
    ) -> Result<(), CoreError> {
        if id == 0 || revision == 0 {
            return Err(CoreError::Invalid);
        }
        let mut tx = self.begin(actor, "eliminar").await?;
        self.delete_published_template_in_transaction(&mut tx, actor, id, revision, false)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    async fn delete_published_template_in_transaction(
        &self,
        tx: &mut Transaction<'_, MySql>,
        actor: u64,
        id: u64,
        revision: u64,
        include_archived: bool,
    ) -> Result<(), CoreError> {
        let sources = self
            .library
            .delete_form_sources_in_transaction(tx, actor, id, revision, include_archived)
            .await?;
        // Removing a source must not invalidate a submitted document, including
        // direct file references that do not appear among the form copies.
        for source in &sources {
            let submitted: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM licitaciones_archivos a JOIN licitaciones_expedientes e ON e.id=a.expediente_id WHERE a.source_id=? AND e.state='enviada' AND e.deleted_at IS NULL)")
                .bind(source).fetch_one(&mut **tx).await?;
            if submitted {
                return Err(CoreError::Conflict);
            }
        }
        let records: Vec<(u64, u64, serde_json::Value, String)> = sqlx::query_as(
            "SELECT f.id,f.expediente_id,f.source_json,e.state FROM licitaciones_formularios f JOIN licitaciones_expedientes e ON e.id=f.expediente_id FOR UPDATE",
        )
        .fetch_all(&mut **tx)
        .await?;
        let mut affected = std::collections::BTreeSet::new();
        for (copy_id, expedient_id, value, state) in records {
            let form: PublishedForm =
                serde_json::from_value(value).map_err(|_| CoreError::Invalid)?;
            if form.id != id
                && matches!(
                    form.definition.section,
                    bastion_colaboracion::FormSection::Economica
                )
                && form
                    .definition
                    .template_source_id
                    .is_some_and(|source| sources.contains(&source))
            {
                return Err(CoreError::Conflict);
            }
            if form.id == id
                || form
                    .definition
                    .template_source_id
                    .is_some_and(|source| sources.contains(&source))
            {
                if state != "borrador" {
                    // The caller owns the transaction: also roll back the
                    // source purge, aliases and audit events prepared above.
                    return Err(CoreError::Conflict);
                }
                sqlx::query("DELETE FROM licitaciones_formularios WHERE id=?")
                    .bind(copy_id)
                    .execute(&mut **tx)
                    .await?;
                affected.insert(expedient_id);
            }
        }
        for expedient_id in affected {
            sqlx::query("UPDATE licitaciones_expedientes SET version=version+1,updated_by=?,updated_at=UTC_TIMESTAMP(6) WHERE id=?")
                .bind(actor).bind(expedient_id).execute(&mut **tx).await?;
        }
        CoreAdmin::record_domain_event(
            tx,
            actor,
            "licitaciones",
            "form.template.delete",
            &id.to_string(),
            serde_json::json!({"revision":revision}),
        )
        .await?;
        Ok(())
    }
    pub async fn delete_all_legal_templates(&self, actor: u64) -> Result<usize, CoreError> {
        let mut tx = self.begin(actor, "eliminar").await?;
        self.admin
            .require_system_administrator_in_transaction(&mut tx, actor)
            .await?;
        let forms: Vec<(u64, u64, serde_json::Value)> = sqlx::query_as("SELECT f.id,f.current_revision,v.definition_json FROM colaboracion_formularios f JOIN colaboracion_formulario_versiones v ON v.form_id=f.id AND v.revision=f.current_revision FOR UPDATE")
            .fetch_all(&mut *tx).await?;
        let mut count = 0;
        for (id, revision, value) in forms {
            let definition: bastion_colaboracion::FormDefinition =
                serde_json::from_value(value).map_err(|_| CoreError::Invalid)?;
            if matches!(
                definition.section,
                bastion_colaboracion::FormSection::Economica
            ) {
                continue;
            }
            self.delete_published_template_in_transaction(&mut tx, actor, id, revision, true)
                .await?;
            count += 1;
        }
        tx.commit().await?;
        Ok(count)
    }
    pub async fn save_initial_forms(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        input: InitialFormsInput,
    ) -> Result<Expedient, CoreError> {
        let mut seen = std::collections::BTreeSet::new();
        if input.forms.iter().any(|key| {
            !matches!(key.as_str(), "integridad" | "oferente") || !seen.insert(key.as_str())
        }) {
            return Err(CoreError::Invalid);
        }
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        for key in &input.forms {
            if !current.initial_forms.contains(key) {
                let enabled: Option<bool> = sqlx::query_scalar("SELECT enabled FROM licitaciones_formularios_instalados WHERE form_key=? FOR UPDATE")
                    .bind(key).fetch_optional(&mut *tx).await?;
                if enabled != Some(true) {
                    return Err(CoreError::NotFound);
                }
            }
        }
        if current.initial_forms == input.forms {
            tx.commit().await?;
            return Ok(current);
        }
        sqlx::query("UPDATE licitaciones_expedientes SET initial_forms_json=? WHERE id=?")
            .bind(serde_json::to_value(input.forms).map_err(|_| CoreError::Invalid)?)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        bump(&mut tx, actor, id, expected).await?;
        let result = load(&mut tx, id).await?;
        event(&mut tx, actor, "pdf.forms", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn mark_sent(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
    ) -> Result<Expedient, CoreError> {
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        let generating: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM licitaciones_pdf_jobs WHERE expediente_id=? AND state IN ('queued','running','uploading'))")
            .bind(id).fetch_one(&mut *tx).await?;
        if generating {
            return Err(CoreError::Conflict);
        }
        bump(&mut tx, actor, id, expected).await?;
        sqlx::query("UPDATE licitaciones_expedientes SET state='enviada' WHERE id=?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        let sent = load(&mut tx, id).await?;
        // Only the status changed. The current PDF still represents the same content.
        sqlx::query("UPDATE licitaciones_pdf_jobs SET expediente_version=? WHERE expediente_id=? AND expediente_version=? AND state='ready'")
            .bind(sent.version).bind(id).bind(expected).execute(&mut *tx).await?;
        event(&mut tx, actor, "expedient.mark_sent", id, sent.version).await?;
        tx.commit().await?;
        Ok(sent)
    }

    pub async fn delete(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        confirm: u64,
    ) -> Result<(), CoreError> {
        if id != confirm {
            return Err(CoreError::Invalid);
        }
        let mut tx = self.begin(actor, "eliminar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, expected)?;
        bump(&mut tx, actor, id, expected).await?;
        crate::attachments::enqueue_expedient_deletion(&mut tx, id).await?;
        sqlx::query("UPDATE licitaciones_pdf_jobs SET state=IF(state='ready','expired','failed'),cleanup_pending=1,cleanup_after=NULL,updated_at=UTC_TIMESTAMP(6) WHERE expediente_id=? AND state IN ('ready','queued')")
            .bind(id).execute(&mut *tx).await?;
        sqlx::query("UPDATE licitaciones_expedientes SET deleted_at=UTC_TIMESTAMP(6) WHERE id=?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        event(&mut tx, actor, "expedient.delete", id, expected + 1).await?;
        tx.commit().await?;
        Ok(())
    }
}
pub(crate) fn key_hash(key: &str) -> Result<Vec<u8>, CoreError> {
    if !(16..=128).contains(&key.len())
        || !key
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return Err(CoreError::Invalid);
    }
    Ok(Sha256::digest(key.as_bytes()).to_vec())
}
pub(crate) fn editable(e: &Expedient, version: u64) -> Result<(), CoreError> {
    if e.version != version {
        return Err(CoreError::PreconditionFailed);
    }
    if e.state != "borrador" {
        return Err(CoreError::Conflict);
    }
    Ok(())
}
pub(crate) async fn bump(
    tx: &mut Transaction<'_, MySql>,
    actor: u64,
    id: u64,
    expected: u64,
) -> Result<(), CoreError> {
    let next = expected.checked_add(1).ok_or(CoreError::Invalid)?;
    sqlx::query("UPDATE licitaciones_expedientes SET version=?,updated_by=?,updated_at=UTC_TIMESTAMP(6) WHERE id=? AND version=?")
        .bind(next).bind(actor).bind(id).bind(expected).execute(&mut **tx).await?;
    Ok(())
}
pub(crate) async fn load(tx: &mut Transaction<'_, MySql>, id: u64) -> Result<Expedient, CoreError> {
    let e:ExpedientSummary=sqlx::query_as("SELECT id,name,version,state FROM licitaciones_expedientes WHERE id=? AND deleted_at IS NULL FOR UPDATE")
        .bind(id).fetch_optional(&mut **tx).await?.ok_or(CoreError::NotFound)?;
    let rows:Vec<(u64,serde_json::Value,serde_json::Value)>=sqlx::query_as("SELECT id,source_json,values_json FROM licitaciones_formularios WHERE expediente_id=? ORDER BY id")
        .bind(id).fetch_all(&mut **tx).await?;
    let global_json: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT variables_json FROM licitaciones_expedientes WHERE id=?")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let variables: Vec<GlobalVariable> = global_json
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| CoreError::Invalid)?
        .unwrap_or_default();
    GlobalVariablesInput {
        variables: variables.clone(),
    }
    .validate()?;
    let mut forms = Vec::with_capacity(rows.len());
    for (id, source, values) in rows {
        let source: PublishedForm =
            serde_json::from_value(source).map_err(|_| CoreError::Invalid)?;
        if source.definition.hash()? != source.hash {
            return Err(CoreError::Conflict);
        }
        let legacy_values = serde_json::from_value(values).map_err(|_| CoreError::Invalid)?;
        source.definition.validate_values(&legacy_values)?;
        let values = source
            .definition
            .variables
            .iter()
            .filter_map(|field| {
                variables
                    .iter()
                    .find(|v| v.key == field.key && v.kind == field.kind)
                    .and_then(|v| v.value.clone())
                    .map(|value| (field.key.clone(), value))
            })
            .collect();
        let missing_required = source.definition.validate_values(&values)?;
        forms.push(FormCopy {
            id,
            source,
            values,
            legacy_values,
            missing_required,
        });
    }
    let initial_json: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT initial_forms_json FROM licitaciones_expedientes WHERE id=?")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let initial_forms: Vec<String> = initial_json
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| CoreError::Invalid)?
        .unwrap_or_default();
    let mut seen = std::collections::BTreeSet::new();
    if initial_forms
        .iter()
        .any(|key| !matches!(key.as_str(), "integridad" | "oferente") || !seen.insert(key))
    {
        return Err(CoreError::Invalid);
    }
    let columns_json: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT price_columns_json FROM licitaciones_expedientes WHERE id=?")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let price_columns: Option<Vec<crate::PriceColumn>> = columns_json
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| CoreError::Invalid)?;
    if let Some(columns) = &price_columns {
        crate::price_columns::validate_stored(columns)?;
    }
    Ok(Expedient {
        id: e.id,
        name: e.name,
        version: e.version,
        state: e.state,
        forms,
        variables,
        initial_forms,
        price_columns,
    })
}
async fn receipt(
    tx: &mut Transaction<'_, MySql>,
    actor: u64,
    key: &[u8],
    hash: &[u8],
) -> Result<Option<Expedient>, CoreError> {
    let row:Option<(Vec<u8>,u64,serde_json::Value)>=sqlx::query_as("SELECT request_hash,expediente_id,response_json FROM licitaciones_recibos WHERE actor_id=? AND key_hash=?")
        .bind(actor).bind(key).fetch_optional(&mut **tx).await?;
    match row {
        Some((old, id, value)) => {
            if old != hash {
                return Err(CoreError::Conflict);
            }
            // Never resurrect or expose a deleted record through an old receipt.
            let exists: Option<u64> = sqlx::query_scalar(
                "SELECT id FROM licitaciones_expedientes WHERE id=? AND deleted_at IS NULL",
            )
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
            if exists.is_none() {
                return Err(CoreError::NotFound);
            }
            Ok(Some(
                serde_json::from_value(value).map_err(|_| CoreError::Invalid)?,
            ))
        }
        None => Ok(None),
    }
}
async fn save_receipt(
    tx: &mut Transaction<'_, MySql>,
    actor: u64,
    key: &[u8],
    hash: &[u8],
    result: &Expedient,
) -> Result<(), CoreError> {
    sqlx::query("INSERT INTO licitaciones_recibos (actor_id,key_hash,request_hash,expediente_id,response_json) VALUES (?,?,?,?,?)")
        .bind(actor).bind(key).bind(hash).bind(result.id).bind(serde_json::to_value(result).map_err(|_|CoreError::Invalid)?).execute(&mut **tx).await?;
    Ok(())
}
pub(crate) async fn event(
    tx: &mut Transaction<'_, MySql>,
    actor: u64,
    action: &str,
    id: u64,
    version: u64,
) -> Result<(), CoreError> {
    CoreAdmin::record_domain_event(
        tx,
        actor,
        "licitaciones",
        action,
        &id.to_string(),
        serde_json::json!({"version":version}),
    )
    .await
}
