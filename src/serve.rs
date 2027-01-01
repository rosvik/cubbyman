use crate::{commands, config::Config, middleware::basic_authenticate, traits::ToPath};
use axum::{
    Router,
    extract::{Query, State},
    middleware,
    response::IntoResponse,
    routing::{get, post},
};
use clio::Input;

const CRATE_NAME: &str = env!("CARGO_PKG_NAME");
const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone)]
struct AppState {
    config_arg: Input,
    socket: bollard::Docker,
}

pub async fn serve(socket: bollard::Docker, config_arg: Input) {
    let state = AppState { config_arg, socket };
    let app = Router::new()
        .route(
            "/",
            get(|| async { format!("{CRATE_NAME} v{CRATE_VERSION}") }),
        )
        .nest_service("/api/cubbyman/v1", api_router(state));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8600").await.unwrap();

    println!("Listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

fn api_router(state: AppState) -> Router {
    let auth = middleware::from_fn_with_state(state.clone(), basic_authenticate);
    Router::new()
        .route("/", get(|| async { "Authenticated" }))
        .route("/reload", post(reload))
        .layer(auth)
        .with_state(state)
}

#[derive(Debug, serde::Deserialize)]
struct ReloadQuery {
    name: Option<String>,
}
async fn reload(
    Query(query): Query<ReloadQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    println!("Reloading {}", query.name.as_deref().unwrap_or("all"));
    let config = match Config::load(&state.config_arg.to_path_buf()) {
        Ok(config) => config,
        Err(e) => {
            println!("Unable to load config file: {e}");
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
        }
    };

    let result = match query.name {
        Some(name) => commands::system::reload(&state.socket, &config, &name).await,
        None => {
            commands::system::reload_all(&state.socket, &config).await;
            Ok(())
        }
    };

    if let Err(e) = result {
        println!("Error reloading container: {e}");
        (axum::http::StatusCode::NOT_FOUND, e.to_string()).into_response()
    } else {
        (axum::http::StatusCode::OK, "Reloaded").into_response()
    }
}
