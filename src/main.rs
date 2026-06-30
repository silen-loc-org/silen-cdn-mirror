mod docs;
mod files;
mod routes;
mod views;

use actix_web::{App, HttpServer};
use routes::{index, serve_docs, serve_fixi_js, serve_tachyons};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting fixi CDN server on http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(serve_tachyons)
            .service(serve_fixi_js)
            .service(serve_docs)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
