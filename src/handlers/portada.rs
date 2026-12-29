use askama::Template;
use axum::response::Html;
use crate::error::AppError;

// (país, zona horaria)
const RELOJES: &[(&str, &str)] = &[
    ("España", "Europe/Madrid"),
    ("Venezuela", "America/Caracas"),
    ("Argentina", "America/Argentina/Buenos_Aires"),
    ("México", "America/Mexico_City"),
];

#[derive(Template)]
#[template(path = "pages/portada.html")]
struct Portada {
    relojes: &'static [(&'static str, &'static str)],
}

pub async fn mostrar() -> Result<Html<String>, AppError> {
    Ok(Html(Portada { relojes: RELOJES }.render()?))
}