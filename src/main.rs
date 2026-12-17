use std::time::Duration;

use tokio::net::TcpListener;
use crate::{handlers::item_handlers, repositories::item_repo::ItemRepositories};
use axum::{
    Router,
    routing::{delete, get},
};
use sqlx::postgres::PgPoolOptions;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod error;
mod handlers;
mod models;
mod repositories;

#[derive(Clone)]
pub struct AppState {
    pub item_repo: ItemRepositories,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "my_rust_api=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await
        .expect("Failed to connect to Database");

    let state = AppState {
        item_repo: ItemRepositories::new(pool),
    };

    let app: Router<AppState> = Router::new()
        .route(
            "/items",
            get(item_handlers::find_all).post(item_handlers::create_item),
        )
        .route(
            "/item/{:id}",
            delete(item_handlers::delete_item)
                .patch(item_handlers::update_item)
                .get(item_handlers::find_by_id),
        );
    let app = app.layer(TraceLayer::new_for_http()).with_state(state);

    let listener = TcpListener::bind(std::env::var("PORT_ADDRESS").expect("0.0.0.0:8000"))
        .await
        .expect("Failed to bind port at 8000");

    tracing::info!("Listening on http://0.0.0.0:8000");
    axum::serve(listener, app).await.unwrap();
}
