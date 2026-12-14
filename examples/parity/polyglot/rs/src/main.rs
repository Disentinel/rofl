use axum::routing::{get, post};
use axum::Router;

const PORT: u16 = 3918;

async fn health() -> &'static str {
    "ok"
}

async fn list_users() -> &'static str {
    "users"
}

async fn add_user() -> &'static str {
    "added"
}

async fn get_user() -> &'static str {
    "user"
}

async fn upload() -> &'static str {
    "stored"
}

async fn admin() -> &'static str {
    "admin"
}

fn api() -> Router {
    Router::new()
        .route("/users", get(list_users).post(add_user))
        .route("/users/:id", get(get_user))
}

#[tokio::main]
async fn main() {
    let files = Router::new().route("/upload", post(upload));
    let app = Router::new()
        .route("/health", get(health))
        .route("/admin", get(admin))
        .nest("/api", api())
        .nest("/files", files);
    let addr = format!("127.0.0.1:{}", PORT);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
