use axum::{
    Router,
    routing::{get, post},
    response::sse::{Event, KeepAlive, Sse}
};
use tower_http::services::ServeDir;
use tower::ServiceBuilder;

#[tokio::main]
async fn main() {
    let app: Router = Router::new()
        .route("/auth", post(auth))
        .nest_service("/",
            ServiceBuilder::new()
            .service(ServeDir::new("static")))
        .route("/message", post(message))
        .route("/events", get(event));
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
