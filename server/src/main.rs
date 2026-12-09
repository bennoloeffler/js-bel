use axum::{extract::Path, routing::get, Json, Router};
use serde::Serialize;
use tower_http::services::{ServeDir, ServeFile};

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

/// API routes plus the built frontend (`trunk build` output) as static files.
fn app(static_dir: &str) -> Router {
    let index = ServeFile::new(format!("{static_dir}/index.html"));
    Router::new()
        .route("/api/square/{n}", get(square))
        .route("/health", get(|| async { "ok" }))
        .fallback_service(ServeDir::new(static_dir).fallback(index))
}

#[tokio::main]
async fn main() {
    // STATIC_DIR: where `trunk build` wrote the frontend (default: frontend/dist in this repo).
    let static_dir = std::env::var("STATIC_DIR")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../frontend/dist").into());
    // PORT is set by hosting platforms (Render, Fly, ...): listen on all interfaces then.
    let addr = match (std::env::var("PORT"), std::env::var("ADDR")) {
        (Ok(port), _) => format!("0.0.0.0:{port}"),
        (_, Ok(addr)) => addr,
        _ => "127.0.0.1:3000".into(),
    };
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("cannot bind {addr}: {e}"));
    println!("listening on http://{addr}, serving {static_dir}");
    axum::serve(listener, app(&static_dir))
        .await
        .expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get(uri: &str) -> (StatusCode, String) {
        let resp = app("does-not-exist")
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = resp.status();
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn square_returns_json() {
        let (status, body) = get("/api/square/15").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, r#"{"input":15,"result":225}"#);
    }

    #[tokio::test]
    async fn square_rejects_non_numbers() {
        let (status, _) = get("/api/square/abc").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn health_is_ok() {
        assert_eq!(get("/health").await, (StatusCode::OK, "ok".into()));
    }
}
