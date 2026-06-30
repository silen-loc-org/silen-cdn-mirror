mod config;
mod docs;
mod files;
mod routes;
mod views;

use actix_web::{web, App, HttpServer};
use config::AppConfig;
use routes::{index, serve_docs, serve_fixi_js, serve_tachyons};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = AppConfig::from_env();
    let base_url = config.base_url();
    let port = config.port.parse().unwrap_or(8080);
    println!("Starting fixi CDN server on {}", base_url);
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(config.clone()))
            .service(index)
            .service(serve_tachyons)
            .service(serve_fixi_js)
            .service(serve_docs)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
