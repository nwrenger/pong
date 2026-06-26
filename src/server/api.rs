use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use gluer::{generate, metadata};
use serde::Deserialize;

use crate::{
    hardware::Status,
    ping::{Ping, stats::read_log},
    server::ServerState,
};

#[metadata]
#[derive(Deserialize, Copy, Clone)]
#[serde(default)]
struct TimeQuery {
    #[meta(optional)]
    offset: usize,
    #[meta(optional)]
    count: usize,
    #[meta(optional)]
    start: i64,
    #[meta(optional)]
    end: i64,
}
impl Default for TimeQuery {
    fn default() -> Self {
        Self {
            offset: 0,
            count: 60,
            start: 0,
            end: 0,
        }
    }
}

pub fn router() -> Router<Arc<ServerState>> {
    generate! {
        prefix = "/api",
        routes = {
            "/status" = get(status),
            "/pings" = get(pings),
        },
        output = "view/src/lib/api.ts"
    }
}

#[metadata]
/// Returns the current system status of the server.
async fn status() -> Json<Status> {
    let status = Status::request();
    Json(status)
}

#[metadata]
/// Returns the ping entries from the server's log file, filtered by the provided query parameters.
async fn pings(
    State(state): State<Arc<ServerState>>,
    Query(query): Query<TimeQuery>,
) -> Json<Vec<Ping>> {
    Json(read_log(
        &state.logs,
        query.offset,
        query.count,
        query.start,
        query.end,
    ))
}
