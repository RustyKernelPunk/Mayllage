use axum::{
    Router,
    routing::{get, post},
    response::sse::{Event, KeepAlive, Sse}
};
use tower_http::services::ServeDir;
use tower::ServiceBuilder;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/auth", post(auth))
        .nest_service("/",
            ServiceBuilder::new()
            .service(ServeDir::new("static")))
        .route("/message", post(message))
        .route("/events", get(event));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.expect("Failed to bind server");

    let server = axum::serve(listener, app).await.expect("Failed to start server");
}
async fn auth(){
    todo!();
}
async fn message(){
    todo!();
}
async fn event(){
    todo!();
}
