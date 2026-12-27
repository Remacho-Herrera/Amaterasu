use axum::{routing::get, Router};
use tower_http::services::ServeDir;

use crate::handlers::portada;

pub fn router() -> Router {
    Router::new()
        .route("/", get(portada::mostrar))
        .route("/health", get(|| async { "OK" }))
        .nest_service("/static", ServeDir::new("static"))
}