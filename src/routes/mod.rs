use std::any::Any;
use axum::{response::{IntoResponse, Response}, routing::get, Router};
use tower_http::{catch_panic::CatchPanicLayer, services::ServeDir, trace::TraceLayer};

use crate::{error::AppError, handlers::portada};

pub fn router() -> Router {
    Router::new()
        .route("/", get(portada::mostrar))
        .route("/health", get(|| async { "OK" }))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(no_encontrado)
        .layer(CatchPanicLayer::custom(panico))
        .layer(TraceLayer::new_for_http())
}

async fn no_encontrado() -> Result<Response, AppError> {
    Err(AppError::NoEncontrado)
}

fn panico(_err: Box<dyn Any + Send +'static>) -> Response {
    AppError::Interno("Se ha producido un error inesperado.".to_string()).into_response()
}