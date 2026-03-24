use crate::{
    feature::health,
    shared::app::state::AppState,
};
use axum::{
    Router,
    routing::get,
};

pub(crate) fn init(state: AppState) -> Router {
    Router::new()
        .route("/v1/health", get(health::handler::live))
        .with_state(state)
}
