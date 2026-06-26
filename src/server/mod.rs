pub mod api;

use std::{path::PathBuf, sync::Arc, time::Duration};

use axum::{
    BoxError, Router,
    body::Body,
    error_handling::HandleErrorLayer,
    extract::{Path, Request, State},
    http::{HeaderValue, StatusCode},
    response::IntoResponse,
    routing::get,
};
use tower::{ServiceBuilder, ServiceExt};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing::{error, info};

use crate::Args;

pub struct ServerState {
    pub view: PathBuf,
    pub logs: PathBuf,
    pub interval: u64,
    pub target_server: String,
}

pub async fn start(args: Args) {
    let app = Router::new()
        .nest("/api", api::router())
        .route("/", get(static_index))
        .route("/{*file}", get(static_assets))
        .layer(
            ServiceBuilder::new()
                .layer(
                    CorsLayer::new()
                        .allow_origin(args.host.parse::<HeaderValue>().unwrap())
                        .allow_methods(Any),
                )
                .layer(CompressionLayer::new())
                .layer(HandleErrorLayer::new(|error: BoxError| async move {
                    if error.is::<tower::timeout::error::Elapsed>() {
                        Ok(StatusCode::REQUEST_TIMEOUT)
                    } else {
                        error!("Internal server error: {error}");
                        Err(StatusCode::INTERNAL_SERVER_ERROR)
                    }
                }))
                .timeout(Duration::from_secs(10))
                .layer(TraceLayer::new_for_http())
                .into_inner(),
        )
        .with_state(Arc::new(ServerState {
            view: args.view,
            logs: args.logs,
            interval: args.interval,
            target_server: args.target_server,
        }));

    let listener = tokio::net::TcpListener::bind(&args.host).await.unwrap();

    info!("Server starting on \"{}\"", args.host);

    axum::serve(listener, app).await.unwrap();
}

async fn static_index(
    State(state): State<Arc<ServerState>>,
    req: Request<Body>,
) -> impl IntoResponse {
    ServeFile::new(state.view.join("index.html"))
        .oneshot(req)
        .await
        .unwrap()
        .into_response()
}

async fn static_assets(
    State(state): State<Arc<ServerState>>,
    Path(file): Path<String>,
    req: Request<Body>,
) -> impl IntoResponse {
    if !file.contains('.') {
        ServeFile::new(state.view.join(file).with_extension("html"))
            .oneshot(req)
            .await
            .unwrap()
            .into_response()
    } else {
        ServeDir::new(state.view.clone())
            .oneshot(req)
            .await
            .unwrap()
            .into_response()
    }
}
