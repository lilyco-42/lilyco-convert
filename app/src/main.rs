use lilyco::prelude::*;
use std::path::PathBuf;
#[derive(App)]
#[app(run = "convert")]
struct Convert {
    #[arg(must_exist = true)]
    input: PathBuf,
    output: String,
}
// Lilyco facade serializes command results.
fn convert(a: &Convert, _: &Context) -> Result<serde_json::Value, AppError> {
    let cfg = toml::from_str(&std::fs::read_to_string("settings.toml")?)
        .map_err(|e| AppError::InvalidInput(e.to_string()))?;
    let bytes = std::thread::scope(|s| {
        s.spawn(|| {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?
                .block_on(convert_core::file(
                    cfg,
                    &a.input,
                    std::path::Path::new(&a.output),
                ))
        })
        .join()
    })
    .map_err(|_| AppError::Runtime("E_WORKER".into()))?
    .map_err(|e| AppError::Runtime(e.to_string()))?;
    Ok(serde_json::json!({"bytes":bytes,"output":a.output}))
}
fn main() {
    lilyco::run::<Convert>()
}
