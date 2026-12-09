use axum::{extract::Path, routing::get, Json, Router};
use serde::Serialize;
use tower_http::services::ServeDir;

#[derive(Serialize)]
struct Square {
    input: i64,
    result: i64,
}

async fn square(Path(n): Path<i64>) -> Json<Square> {
    Json(Square {
        input: n,
        result: n.saturating_mul(n),
    })
}

#[tokio::main]
async fn main() {
    // Static files: index.html from frontend/static, wasm bundle from frontend/pkg.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../frontend");
    let app = Router::new()
        .route("/api/square/{n}", get(square))
        .nest_service("/pkg", ServeDir::new(format!("{root}/pkg")))
        .fallback_service(ServeDir::new(format!("{root}/static")));

    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("listening on http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
