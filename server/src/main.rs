use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let web = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/dist");
    let base = atelierflow::db::abrir("atelierflow.db").expect("no se pudo abrir la base");
    let app = atelierflow::api::rutas(base).fallback_service(ServeDir::new(web));
    let escucha = tokio::net::TcpListener::bind("127.0.0.1:3000").await.expect("puerto ocupado");
    println!("AtelierFlow en http://localhost:3000");
    axum::serve(escucha, app).await.expect("fallo el servidor");
}
