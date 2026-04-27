use axum::{routing::get, Json, Router};

use crate::gpu::get_gpu_info;

pub async fn run() {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/gpu", get(gpu_api));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn index() -> &'static str {
    r#"
    <!DOCTYPE html>
    <html>
    <head>
        <meta charset="utf-8">
        <meta http-equiv="refresh" content="5">
        <title>GPU Monitor</title>
    </head>
    <body>
        <h1>GPU Monitor</h1>
        <p>Open <a href="/api/gpu">/api/gpu</a> to see GPU status.</p>
    </body>
    </html>
    "#
}

async fn gpu_api() -> Json<Vec<crate::models::GpuInfo>> {
    Json(get_gpu_info())
}