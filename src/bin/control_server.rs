use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tiktok_fishing_game::control::{ControlSettings, ControlState, LiveEvent};

type Shared = Arc<Mutex<ControlState>>;

async fn index() -> Html<&'static str> {
    Html(include_str!("../../web/control.html"))
}

async fn get_state(State(s): State<Shared>) -> impl IntoResponse {
    match s.lock() {
        Ok(v) => (StatusCode::OK, Json(v.clone())).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn settings(State(s): State<Shared>, Json(v): Json<ControlSettings>) -> impl IntoResponse {
    match s.lock() {
        Ok(mut state) => {
            state.apply_settings(v);
            (StatusCode::OK, Json(state.clone())).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn event(State(s): State<Shared>, Json(v): Json<LiveEvent>) -> impl IntoResponse {
    match s.lock() {
        Ok(mut state) => {
            state.apply_event(v);
            (StatusCode::ACCEPTED, Json(state.clone())).into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(ControlState::default()));
    let clock = Arc::clone(&state);
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_millis(100));
        loop {
            ticker.tick().await;
            if let Ok(mut state) = clock.lock() {
                state.advance_time(100);
            }
        }
    });
    let app = Router::new()
        .route("/", get(index))
        .route("/api/state", get(get_state))
        .route("/api/settings", post(settings))
        .route("/api/event", post(event))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8787")
        .await
        .expect("bind control server");
    println!("Fishing Control: http://127.0.0.1:8787");
    axum::serve(listener, app)
        .await
        .expect("serve control panel");
}
