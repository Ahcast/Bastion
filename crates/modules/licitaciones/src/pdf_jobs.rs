//! Persisted PDF queue; source content and credentials are never stored here.
use crate::{
    TenderService,
    service::{editable, event, load},
};
use bastion_core::{CoreError, DocumentService};
use serde::Serialize;

#[derive(Clone, Serialize, sqlx::FromRow)]
pub struct PdfJob {
    pub id: String,
    pub expediente_id: u64,
    pub expediente_version: u64,
    pub state: String,
    pub byte_size: Option<u64>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

fn job_id(id: &str) -> Result<(), CoreError> {
    if id.len() != 48
        || !id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(CoreError::Invalid);
    }
    Ok(())
}

// One API process owns staging, broker work and upload at a time. Unlike a
// database lease, this lock cannot expire during a network interruption. It is
// released by the OS on restart and its descriptor is not inherited on exec.
#[cfg(target_os = "linux")]
fn coordinator_lock() -> Result<Option<std::fs::File>, CoreError> {
    coordinator_lock_at(std::path::Path::new(
        "/var/lib/bastion-tender/incoming/.pdf-coordinator.lock",
    ))
}

#[cfg(target_os = "linux")]
fn coordinator_lock_at(path: &std::path::Path) -> Result<Option<std::fs::File>, CoreError> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .map_err(|_| CoreError::Overloaded)?;
    let info = file.metadata().map_err(|_| CoreError::Overloaded)?;
    let owner = std::fs::metadata("/proc/self").map_err(|_| CoreError::Overloaded)?;
    if !info.is_file() || info.nlink() != 1 || info.uid() != owner.uid() || info.mode() & 0o077 != 0
    {
        return Err(CoreError::Overloaded);
    }
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(_) => Err(CoreError::Overloaded),
    }
}

#[cfg(not(target_os = "linux"))]
fn coordinator_lock() -> Result<Option<std::fs::File>, CoreError> {
    Err(CoreError::Overloaded)
}

#[cfg(target_os = "linux")]
async fn broker_idle(identifier: &str) -> Result<bool, CoreError> {
    job_id(identifier)?;
    let identifier = identifier.to_owned();
    tokio::task::spawn_blocking(move || {
        use std::{
            io::{Read, Write},
            os::unix::net::UnixStream,
            time::Duration,
        };
        let mut socket = UnixStream::connect("/run/bastion-tender-launcher.sock")
            .map_err(|_| CoreError::Overloaded)?;
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(|_| CoreError::Overloaded)?;
        socket
            .set_write_timeout(Some(Duration::from_secs(5)))
            .map_err(|_| CoreError::Overloaded)?;
        socket
            .write_all(format!("status:{identifier}\n").as_bytes())
            .map_err(|_| CoreError::Overloaded)?;
        let mut response = [0u8; 5];
        socket
            .read_exact(&mut response)
            .map_err(|_| CoreError::Overloaded)?;
        match &response {
            b"idle\n" => Ok(true),
            b"busy\n" => Ok(false),
            // Old/unavailable brokers fail closed; deploy the broker first.
            _ => Err(CoreError::Overloaded),
        }
    })
    .await
    .map_err(|_| CoreError::Overloaded)?
}

#[cfg(not(target_os = "linux"))]
async fn broker_idle(_identifier: &str) -> Result<bool, CoreError> {
    Err(CoreError::Overloaded)
}

#[cfg(all(test, target_os = "linux"))]
mod recovery_tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn coordinator_is_exclusive_releases_on_close_and_rejects_unsafe_files() {
        let root = std::env::temp_dir().join(format!(
            "tender-coordinator-{}",
            DocumentService::object_suffix()
        ));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("owner.lock");
        let held = coordinator_lock_at(&path).unwrap().unwrap();
        assert!(coordinator_lock_at(&path).unwrap().is_none());
        drop(held);
        drop(coordinator_lock_at(&path).unwrap().unwrap());
        symlink(&path, root.join("symlink.lock")).unwrap();
        assert!(coordinator_lock_at(&root.join("symlink.lock")).is_err());
        std::fs::hard_link(&path, root.join("hardlink.lock")).unwrap();
        assert!(coordinator_lock_at(&path).is_err());
        std::fs::remove_file(root.join("hardlink.lock")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
        assert!(coordinator_lock_at(&path).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}

impl TenderService {
    /// Queue one version of an expediente. A row lock serializes duplicate
    /// requests; the worker will recheck permissions and the source version.
    pub async fn create_pdf_job(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
    ) -> Result<PdfJob, CoreError> {
        let mut tx = self.begin(actor, "editar").await?;
        let exp = load(&mut tx, id).await?;
        editable(&exp, expected)?;
        let current:Option<PdfJob>=sqlx::query_as("SELECT id,expediente_id,expediente_version,state,byte_size,created_at,updated_at FROM licitaciones_pdf_jobs WHERE expediente_id=? AND state IN ('queued','running','uploading') ORDER BY created_at DESC LIMIT 1")
            .bind(id).fetch_optional(&mut *tx).await?;
        if let Some(job) = current {
            if job.expediente_version != expected {
                return Err(CoreError::Conflict);
            }
            tx.commit().await?;
            return Ok(job);
        }
        let job = DocumentService::object_suffix();
        let key = format!("licitaciones/{id}/pdf/{job}.pdf");
        sqlx::query("INSERT INTO licitaciones_pdf_jobs(id,expediente_id,actor_id,expediente_version,state,object_key) VALUES (?,?,?,?,'queued',?)")
            .bind(&job).bind(id).bind(actor).bind(expected).bind(key).execute(&mut *tx).await?;
        let result:PdfJob=sqlx::query_as("SELECT id,expediente_id,expediente_version,state,byte_size,created_at,updated_at FROM licitaciones_pdf_jobs WHERE id=?")
            .bind(&job).fetch_one(&mut *tx).await?;
        event(&mut tx, actor, "pdf.queue", id, expected).await?;
        tx.commit().await?;
        Ok(result)
    }
    pub async fn pdf_job(&self, actor: u64, id: u64, job: &str) -> Result<PdfJob, CoreError> {
        job_id(job)?;
        let mut tx = self.begin(actor, "ver").await?;
        load(&mut tx, id).await?;
        let result=sqlx::query_as("SELECT id,expediente_id,expediente_version,state,byte_size,created_at,updated_at FROM licitaciones_pdf_jobs WHERE id=? AND expediente_id=?")
            .bind(job).bind(id).fetch_optional(&mut *tx).await?.ok_or(CoreError::NotFound)?;
        tx.commit().await?;
        Ok(result)
    }
}

struct QueuedPdf {
    id: String,
    expediente_id: u64,
    actor_id: u64,
    expediente_version: u64,
    object_key: String,
}

#[cfg(target_os = "linux")]
pub(crate) struct PrivateJobDir(pub(crate) std::path::PathBuf);
#[cfg(target_os = "linux")]
impl Drop for PrivateJobDir {
    fn drop(&mut self) {
        // Only a fixed incoming directory plus a validated random identifier is
        // ever supplied. A moved job may already be absent; recovery owns it.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl TenderService {
    pub fn pdf_generation_enabled() -> bool {
        cfg!(target_os = "linux")
            && std::env::var("BASTION_TENDER_PDF_ENABLED").as_deref() == Ok("true")
    }

    pub async fn latest_pdf_job(&self, actor: u64, id: u64) -> Result<Option<PdfJob>, CoreError> {
        let mut tx = self.begin(actor, "ver").await?;
        load(&mut tx, id).await?;
        let result=sqlx::query_as("SELECT id,expediente_id,expediente_version,state,byte_size,created_at,updated_at FROM licitaciones_pdf_jobs WHERE expediente_id=? ORDER BY created_at DESC,id DESC LIMIT 1")
            .bind(id).fetch_optional(&mut *tx).await?;
        tx.commit().await?;
        Ok(result)
    }

    async fn authorized_pdf(
        &self,
        actor: u64,
        id: u64,
        job: &str,
    ) -> Result<(u64, String, u64, String, String), CoreError> {
        job_id(job)?;
        let mut tx = self.begin(actor, "ver").await?;
        let exp = load(&mut tx, id).await?;
        let row:Option<(u64,String,Option<u64>,Option<String>,Option<serde_json::Value>)>=sqlx::query_as("SELECT expediente_version,object_key,byte_size,sha256,references_json FROM licitaciones_pdf_jobs WHERE id=? AND expediente_id=? AND state='ready'")
            .bind(job).bind(id).fetch_optional(&mut *tx).await?;
        let (version, key, size, hash, refs) = row.ok_or(CoreError::NotFound)?;
        if exp.version != version {
            return Err(CoreError::PreconditionFailed);
        }
        let references: Vec<(u64, Vec<u8>)> =
            serde_json::from_value(refs.ok_or(CoreError::Invalid)?)
                .map_err(|_| CoreError::Invalid)?;
        for (source, hash) in references {
            if hash.len() != 32 {
                return Err(CoreError::Invalid);
            }
            self.library
                .validate_file_snapshot_in_transaction(&mut tx, actor, source, &hash)
                .await?;
        }
        let result = (
            version,
            key,
            size.ok_or(CoreError::Invalid)?,
            hash.ok_or(CoreError::Invalid)?,
            bastion_core::pdf_filename(&exp.name, &format!("expediente-{id}")),
        );
        tx.commit().await?;
        Ok(result)
    }

    /// Recheck access, the expediente version and every referenced source both
    /// before and after the bounded download. The returned file is unlinked.
    pub async fn download_pdf_job(
        &self,
        actor: u64,
        id: u64,
        job: &str,
    ) -> Result<(std::fs::File, u64), CoreError> {
        let (file, size, _) = self.download_named_pdf_job(actor, id, job).await?;
        Ok((file, size))
    }

    pub async fn download_named_pdf_job(
        &self,
        actor: u64,
        id: u64,
        job: &str,
    ) -> Result<(std::fs::File, u64, String), CoreError> {
        let metadata = self.authorized_pdf(actor, id, job).await?;
        let file = self
            .storage
            .open_tender_pdf(metadata.1.clone(), metadata.2, metadata.3.clone())
            .await?;
        if self.authorized_pdf(actor, id, job).await? != metadata {
            return Err(CoreError::Conflict);
        }
        Ok((file, metadata.2, metadata.4))
    }

    /// One long-lived server task calls this serially. A database row is
    /// claimed before work and sources are reauthorized before publication.
    pub async fn process_one_pdf_job(&self) -> Result<bool, CoreError> {
        if !Self::pdf_generation_enabled() {
            return Ok(false);
        }
        let Some(_owner) = coordinator_lock()? else {
            return Ok(false);
        };
        let mut tx = self.database.pool().begin().await?;
        let enabled: Option<bool> = sqlx::query_scalar("SELECT (included_in_release AND environment_allowed AND enabled) FROM module_registry WHERE module_id='licitaciones' FOR UPDATE").fetch_optional(&mut *tx).await?;
        if enabled != Some(true) {
            tx.commit().await?;
            return Ok(false);
        }
        // With the coordinator lock held, no live API owns these jobs. A
        // privileged read-only check still protects a surviving isolated worker
        // or broker before we change state or schedule any object cleanup.
        let orphan: Option<(String,u64,u64,u64,String)> = sqlx::query_as("SELECT id,expediente_id,actor_id,expediente_version,state FROM licitaciones_pdf_jobs WHERE state IN ('running','uploading') ORDER BY updated_at LIMIT 1 FOR UPDATE")
            .fetch_optional(&mut *tx).await?;
        if let Some((id, expedient, actor, version, previous_state)) = orphan {
            if !broker_idle(&id).await? {
                tx.commit().await?;
                return Ok(false);
            }
            // An upload accepted remotely can finish after an API crash. Give
            // it a settling window longer than the 600s storage timeout; the
            // deployment must also terminate remaining API cgroup children.
            sqlx::query("UPDATE licitaciones_pdf_jobs SET state='failed',cleanup_pending=1,cleanup_after=IF(?,UTC_TIMESTAMP(6)+INTERVAL 15 MINUTE,NULL),updated_at=UTC_TIMESTAMP(6) WHERE id=? AND state IN ('running','uploading')")
                .bind(previous_state == "uploading").bind(id).execute(&mut *tx).await?;
            event(&mut tx, actor, "pdf.interrupted", expedient, version).await?;
            tx.commit().await?;
            return Ok(true);
        }
        let next:Option<(String,u64,u64,u64,String)>=sqlx::query_as("SELECT id,expediente_id,actor_id,expediente_version,object_key FROM licitaciones_pdf_jobs WHERE state='queued' ORDER BY created_at LIMIT 1 FOR UPDATE").fetch_optional(&mut *tx).await?;
        let Some((id, expediente_id, actor_id, expediente_version, object_key)) = next else {
            tx.commit().await?;
            return Ok(false);
        };
        job_id(&id)?;
        sqlx::query("UPDATE licitaciones_pdf_jobs SET state='running',updated_at=UTC_TIMESTAMP(6) WHERE id=? AND state='queued'").bind(&id).execute(&mut *tx).await?;
        tx.commit().await?;
        let job = QueuedPdf {
            id,
            expediente_id,
            actor_id,
            expediente_version,
            object_key,
        };
        if self.run_pdf_job(&job).await.is_err() {
            sqlx::query("UPDATE licitaciones_pdf_jobs SET state='failed',cleanup_pending=1,updated_at=UTC_TIMESTAMP(6) WHERE id=? AND state IN ('running','uploading')")
                .bind(&job.id).execute(self.database.pool()).await?;
        }
        Ok(true)
    }

    #[cfg(not(target_os = "linux"))]
    async fn run_pdf_job(&self, _job: &QueuedPdf) -> Result<(), CoreError> {
        Err(CoreError::Overloaded)
    }

    #[cfg(target_os = "linux")]
    async fn run_pdf_job(&self, job: &QueuedPdf) -> Result<(), CoreError> {
        use std::{fs, os::unix::fs::DirBuilderExt, path::PathBuf};
        job_id(&job.id)?;
        let base = PathBuf::from("/var/lib/bastion-tender/incoming");
        let root = base.join(&job.id);
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder.create(&root).map_err(|_| CoreError::Overloaded)?;
        let _cleanup = PrivateJobDir(root.clone());
        let template_root = std::env::var_os("BASTION_TENDER_TEMPLATE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/opt/bastion-pdf/private-templates-20261029"));
        let bundle = crate::TenderTemplateBundle::from_private_directory(&template_root)?;
        let request = self
            .stage_pdf_inputs(
                job.actor_id,
                job.expediente_id,
                job.expediente_version,
                root.clone(),
                &bundle,
            )
            .await?;
        run_isolated_request(&root, &job.id, &request).await?;
        let result = root.join("result.pdf");
        if !fs::symlink_metadata(&result)
            .map_err(|_| CoreError::Invalid)?
            .file_type()
            .is_file()
        {
            return Err(CoreError::Invalid);
        }
        let file = fs::File::open(&result).map_err(|_| CoreError::Overloaded)?;
        self.check_pdf_job_sources(job, &request.reference_checks, "running", "uploading")
            .await?;
        let (size, hash) = self
            .storage
            .put_tender_pdf_file(job.object_key.clone(), file)
            .await?;
        let mut tx = self.begin(job.actor_id, "editar").await?;
        let current = load(&mut tx, job.expediente_id).await?;
        if current.version != job.expediente_version {
            return Err(CoreError::PreconditionFailed);
        }
        for (id, hash) in &request.reference_checks {
            self.library
                .validate_file_snapshot_in_transaction(&mut tx, job.actor_id, *id, hash)
                .await?;
        }
        let references =
            serde_json::to_value(&request.reference_checks).map_err(|_| CoreError::Invalid)?;
        let result=sqlx::query("UPDATE licitaciones_pdf_jobs SET state='ready',byte_size=?,sha256=?,references_json=?,updated_at=UTC_TIMESTAMP(6) WHERE id=? AND state='uploading'")
            .bind(size).bind(hash).bind(references).bind(&job.id).execute(&mut *tx).await?;
        if result.rows_affected() != 1 {
            return Err(CoreError::Conflict);
        }
        sqlx::query("UPDATE licitaciones_pdf_jobs SET state='expired',cleanup_pending=1,cleanup_after=NULL,updated_at=UTC_TIMESTAMP(6) WHERE expediente_id=? AND id<>? AND state='ready'")
            .bind(job.expediente_id).bind(&job.id).execute(&mut *tx).await?;
        event(
            &mut tx,
            job.actor_id,
            "pdf.generate",
            job.expediente_id,
            job.expediente_version,
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    async fn check_pdf_job_sources(
        &self,
        job: &QueuedPdf,
        references: &[(u64, Vec<u8>)],
        from: &str,
        to: &str,
    ) -> Result<(), CoreError> {
        let mut tx = self.begin(job.actor_id, "editar").await?;
        let current = load(&mut tx, job.expediente_id).await?;
        if current.version != job.expediente_version {
            return Err(CoreError::PreconditionFailed);
        }
        for (id, hash) in references {
            self.library
                .validate_file_snapshot_in_transaction(&mut tx, job.actor_id, *id, hash)
                .await?;
        }
        let result=sqlx::query("UPDATE licitaciones_pdf_jobs SET state=?,updated_at=UTC_TIMESTAMP(6) WHERE id=? AND state=?")
            .bind(to).bind(&job.id).bind(from).execute(&mut *tx).await?;
        if result.rows_affected() != 1 {
            return Err(CoreError::Conflict);
        }
        tx.commit().await?;
        Ok(())
    }

    /// Delete abandoned or superseded PDF objects through the same storage
    /// service; the lease makes cleanup retryable after a server restart.
    pub async fn clean_one_pdf_job(&self) -> Result<bool, CoreError> {
        let mut tx = self.database.pool().begin().await?;
        let row:Option<(String,String)>=sqlx::query_as("SELECT id,object_key FROM licitaciones_pdf_jobs WHERE cleanup_pending=1 AND (cleanup_after IS NULL OR cleanup_after<=UTC_TIMESTAMP(6)) ORDER BY updated_at LIMIT 1 FOR UPDATE").fetch_optional(&mut *tx).await?;
        let Some((id, key)) = row else {
            tx.commit().await?;
            return Ok(false);
        };
        job_id(&id)?;
        sqlx::query("UPDATE licitaciones_pdf_jobs SET cleanup_after=UTC_TIMESTAMP(6)+INTERVAL 15 MINUTE WHERE id=?").bind(&id).execute(&mut *tx).await?;
        tx.commit().await?;
        self.storage.remove_all_versions(key).await?;
        #[cfg(target_os = "linux")]
        {
            let path = std::path::Path::new("/var/lib/bastion-tender/incoming").join(&id);
            match std::fs::remove_dir_all(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(CoreError::Overloaded),
            }
        }
        sqlx::query("UPDATE licitaciones_pdf_jobs SET cleanup_pending=0,cleanup_after=NULL WHERE id=? AND cleanup_pending=1").bind(id).execute(self.database.pool()).await?;
        Ok(true)
    }
}

#[cfg(target_os = "linux")]
pub(crate) async fn run_isolated_request(
    root: &std::path::Path,
    identifier: &str,
    request: &(impl serde::Serialize + Sync),
) -> Result<(), CoreError> {
    use std::{fs, io::Write};
    job_id(identifier)?;
    let bytes = serde_json::to_vec(request).map_err(|_| CoreError::Invalid)?;
    if bytes.len() > 2_000_000 {
        return Err(CoreError::Invalid);
    }
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("request.json"))
        .map_err(|_| CoreError::Overloaded)?;
    f.write_all(&bytes).map_err(|_| CoreError::Overloaded)?;
    drop(f);
    let identifier = identifier.to_owned();
    tokio::task::spawn_blocking(move || {
        use std::{
            io::{Read, Write},
            os::unix::net::UnixStream,
            time::Duration,
        };
        let mut stream = UnixStream::connect("/run/bastion-tender-launcher.sock")
            .map_err(|_| CoreError::Overloaded)?;
        stream
            .set_read_timeout(Some(Duration::from_secs(1850)))
            .map_err(|_| CoreError::Overloaded)?;
        stream
            .set_write_timeout(Some(Duration::from_secs(10)))
            .map_err(|_| CoreError::Overloaded)?;
        stream
            .write_all(format!("{identifier}\n").as_bytes())
            .map_err(|_| CoreError::Overloaded)?;
        let mut response = [0u8; 3];
        stream
            .read_exact(&mut response)
            .map_err(|_| CoreError::Overloaded)?;
        if &response != b"ok\n" {
            return Err(CoreError::Overloaded);
        }
        Ok(())
    })
    .await
    .map_err(|_| CoreError::Overloaded)??;
    Ok(())
}
