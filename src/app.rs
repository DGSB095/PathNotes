use crate::config::Config;

use axum::{
    Router,
    routing::get
};
pub async fn run()
{
    let config = Config::load();
    let app = Router::new()
    .route("/", get(root))
    .route("/hello", get(hello));

    let listener = tokio::net::TcpListener::bind(config.addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn hello() -> &'static str {
    "Hello, world! I'm testing git."
}

async fn root() -> &'static str {
    "It's the root, like index, idk"
}