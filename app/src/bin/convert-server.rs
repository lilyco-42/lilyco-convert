use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use convert_core::*;
use std::sync::Arc;
use utoipa::OpenApi;
type Pool = (Settings, Arc<tokio::sync::Semaphore>);
#[utoipa::path(post,path="/convert",params(Job),request_body(content=Vec<u8>,content_type="application/octet-stream"),responses((status=200,description="Converted document",content_type="application/octet-stream",body=Vec<u8>),(status=422,description="Invalid document")))]
async fn run(
    State((cfg, pool)): State<Pool>,
    Query(job): Query<Job>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Vec<u8>, StatusCode> {
    if headers.get("content-type").and_then(|v| v.to_str().ok()) != Some("application/octet-stream")
    {
        return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let _permit = pool
        .try_acquire()
        .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
    convert(cfg, job, &body).await.map_err(|e| match e {
        Error::Timeout => StatusCode::GATEWAY_TIMEOUT,
        Error::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
        Error::Size => StatusCode::PAYLOAD_TOO_LARGE,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    })
}
#[derive(OpenApi)]
#[openapi(paths(run), components(schemas(Format, Job)))]
struct Api;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg: Settings = toml::from_str(&std::fs::read_to_string("settings.toml")?)?;
    let socket = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, cfg.port)).await?;
    let app = Router::new()
        .route("/convert", post(run))
        .route("/openapi.json", get(async || Json(Api::openapi())))
        .layer(DefaultBodyLimit::max(cfg.max_bytes))
        .with_state((cfg, Arc::new(tokio::sync::Semaphore::new(1))));
    axum::serve(socket, app)
        .with_graceful_shutdown(async {
            if let Err(e) = tokio::signal::ctrl_c().await {
                eprintln!("{e}")
            }
        })
        .await?;
    Ok(())
}
