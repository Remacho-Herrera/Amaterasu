use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use thiserror::Error;

/// error por defecto
#[derive(Debug, Error)]
pub enum AppError {
    #[error("página no encontrada")]
    NoEncontrado,

    #[error("error al generar la plantilla: {0}")]
    Plantilla(#[from] askama::Error),

    #[error("error interno: {0}")]
    Interno(String),
}

#[derive(Template)]
#[template(path = "pages/error.html")]
struct PaginaError {
    codigo: u16,
    mensaje: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (estado, mensaje) = match &self {
            AppError::NoEncontrado => {
                tracing::warn!("{self}");
                (StatusCode::NOT_FOUND, "Esta página no se ha encontrado.")
            }
            _ => {
                // El detalle va al log, nunca al usuario
                tracing::error!("{self}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Algo ha fallado. Inténtalo más tarde.")
            }
        };

        let pagina = PaginaError { codigo: estado.as_u16(), mensaje };
        match pagina.render() {
            Ok(html) => (estado, Html(html)).into_response(),
            Err(_) => (estado, mensaje).into_response(),
        }
    }
}