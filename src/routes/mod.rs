//! HTTP route handlers

use crate::config::AppConfig;
use crate::docs;
use crate::files::{FIXI_JS, TACHYONS_CSS};
use crate::views::index_page;
use actix_web::{web, HttpResponse, Responder, get};

/// Serve the main index page
#[get("/")]
pub async fn index(config: web::Data<AppConfig>) -> impl Responder {
    let base_url = config.base_url();
    HttpResponse::Ok()
        .content_type("text/html")
        .body(index_page(&base_url).into_string())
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
