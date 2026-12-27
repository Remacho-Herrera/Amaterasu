use askama::Template;
use axum::{http::StatusCode, response::Html};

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

pub async fn mostrar() -> Result<Html<String>, StatusCode> {
    Portada { relojes: RELOJES }
        .render()
        .map(Html)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}