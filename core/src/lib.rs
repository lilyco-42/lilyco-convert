use serde::Deserialize;
use std::{
    io::{Read, Write},
    path::Path,
    process::Stdio,
    time::Duration,
};
use utoipa::ToSchema;
#[derive(Debug, Clone, Copy, Deserialize, ToSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Md,
    Html,
    Docx,
    Txt,
}
impl Format {
    pub fn from_path(p: &Path) -> Result<Self, Error> {
        match p
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("md" | "markdown") => Ok(Self::Md),
            Some("html" | "htm") => Ok(Self::Html),
            Some("docx") => Ok(Self::Docx),
            Some("txt") => Ok(Self::Txt),
            _ => Err(Error::Format),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Md => "markdown",
            Self::Html => "html",
            Self::Docx => "docx",
            Self::Txt => "plain",
        }
    }
}
#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub port: u16,
    pub max_bytes: usize,
    pub timeout_secs: u64,
}
#[derive(Deserialize, ToSchema, utoipa::IntoParams)]
#[into_params(parameter_in=Query)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub from: Format,
    pub to: Format,
}
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("E_FORMAT: use md/html/docx input and md/html/docx/txt output")]
    Format,
    #[error("E_SIZE: empty or oversized document")]
    Size,
    #[error("E_IO: check paths and Pandoc installation: {0}")]
    Io(#[from] std::io::Error),
    #[error("E_TIMEOUT: reduce document size")]
    Timeout,
    #[error("E_CONVERT: check input format and resources")]
    Convert,
    #[error("E_SAVE: choose a new writable path: {0}")]
    Save(#[from] tempfile::PersistError),
}
fn read(mut file: std::fs::File, max: usize) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    Read::by_ref(&mut file)
        .take((max as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.is_empty() || bytes.len() > max {
        return Err(Error::Size);
    }
    Ok(bytes)
}
pub async fn convert(cfg: Settings, job: Job, input: &[u8]) -> Result<Vec<u8>, Error> {
    if job.from == Format::Txt {
        return Err(Error::Format);
    }
    if input.is_empty() || input.len() > cfg.max_bytes {
        return Err(Error::Size);
    }
    let tmp = tempfile::tempdir()?;
    let src = tmp.path().join("source");
    std::fs::write(&src, input)?;
    let dst = tmp.path().join("result");
    let mut cmd = tokio::process::Command::new("pandoc");
    cmd.current_dir(tmp.path())
        .args([
            "--sandbox",
            "--fail-if-warnings",
            "--from",
            job.from.name(),
            "--to",
            job.to.name(),
        ])
        .stdin(std::fs::File::open(src)?)
        .stdout(std::fs::File::create(&dst)?)
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let status = tokio::time::timeout(Duration::from_secs(cfg.timeout_secs), cmd.status())
        .await
        .map_err(|_| Error::Timeout)??;
    if !status.success() {
        return Err(Error::Convert);
    }
    read(std::fs::File::open(dst)?, cfg.max_bytes)
}
pub async fn file(cfg: Settings, src: &Path, dst: &Path) -> Result<usize, Error> {
    let job = Job {
        from: Format::from_path(src)?,
        to: Format::from_path(dst)?,
    };
    let input = read(std::fs::File::open(src)?, cfg.max_bytes)?;
    let bytes = convert(cfg, job, &input).await?;
    let mut tmp = tempfile::NamedTempFile::new_in(dst.parent().ok_or(Error::Format)?)?;
    tmp.write_all(&bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(dst)?;
    Ok(bytes.len())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn roundtrip() -> Result<(), Error> {
        let cfg = Settings {
            port: 0,
            max_bytes: 100000,
            timeout_secs: 10,
        };
        let dir = tempfile::tempdir()?;
        let a = dir.path().join("a.md");
        let b = dir.path().join("b.docx");
        let c = dir.path().join("c.md");
        std::fs::write(&a, "# 中文 Lilyco")?;
        file(cfg, &a, &b).await?;
        file(cfg, &b, &c).await?;
        assert!(std::fs::read_to_string(c)?.contains("中文 Lilyco"));
        assert!(matches!(file(cfg, &b, &a).await, Err(Error::Save(_))));
        assert_eq!(std::fs::read_to_string(a)?, "# 中文 Lilyco");
        Ok(())
    }
    #[test]
    fn unknown() {
        assert!(Format::from_path(Path::new("x.lua")).is_err())
    }
}
