//! HTTP route handlers

use actix_web::{get, HttpResponse, Responder};
use crate::files::{TACHYONS_CSS, FIXI_JS};
use crate::views::index_page;
use crate::docs;

/// Serve the main index page
#[get("/")]
pub async fn index() -> impl Responder {
    HttpResponse::Ok().content_type("text/html").body(index_page().into_string())
}

/// Serve tachyons CSS
#[get("/tachyons.css")]
pub async fn serve_tachyons() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/css")
        .body(TACHYONS_CSS)
}

/// Serve fixi JavaScript bundle
#[get("/the-fixi-project@0.1.1.min.js")]
pub async fn serve_fixi_js() -> impl Responder {
    HttpResponse::Ok()
        .content_type("application/javascript")
        .body(FIXI_JS)
}

// Re-export docs handler
pub use docs::serve_docs;
