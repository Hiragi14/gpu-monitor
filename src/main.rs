mod error;
mod gpu;
mod models;
mod server;

#[tokio::main]
async fn main() {
    server::run().await;
}