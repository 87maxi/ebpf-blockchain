use std::sync::Arc;

use axum::{extract::State, response::IntoResponse, Json};

use crate::config::{NodeState, Transaction};

pub async fn rpc_handler(
    State(state): State<Arc<NodeState>>,
    Json(payload): Json<Transaction>,
) -> impl IntoResponse {
    let _ = state.tx_rpc.send(payload).await;
    axum::http::StatusCode::ACCEPTED
}
