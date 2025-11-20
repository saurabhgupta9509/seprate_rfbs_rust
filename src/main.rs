// main.rs
use std::fs;
use std::path::Path;
use chrono::{DateTime, Local};
use warp::Filter;
use log;

mod file_system;
mod models;
mod api;

use crate::api::handlers;
use crate::file_system::FileSystemService;

#[tokio::main]
async fn main() {
    env_logger::init();
    log::info!("🚀 Starting Rust Agent on port 8081");

    let cors = warp::cors()
        .allow_any_origin()
        .allow_methods(vec!["GET", "POST", "OPTIONS"])
        .allow_headers(vec!["Content-Type"]);

    let agent_info = warp::path("api")
        .and(warp::path("agent"))
        .and(warp::path::end())
        .and(warp::get())
        .and_then(handlers::get_agent_info);

    let list_directory = warp::path("api")
        .and(warp::path("files"))
        .and(warp::path("list"))
        .and(warp::path::end())
        .and(warp::post())
        .and(warp::body::json())
        .and_then(handlers::list_directory);

    let get_file_info = warp::path("api")
        .and(warp::path("files"))
        .and(warp::path("info"))
        .and(warp::path::end())
        .and(warp::post())
        .and(warp::body::json())
        .and_then(handlers::get_file_info);

    let search_files = warp::path("api")
        .and(warp::path("files"))
        .and(warp::path("search"))
        .and(warp::path::end())
        .and(warp::post())
        .and(warp::body::json())
        .and_then(handlers::search_files);

    let download_file = warp::path("api")
        .and(warp::path("files"))
        .and(warp::path("download"))
        .and(warp::path::end())
        .and(warp::post())
        .and(warp::body::json())
        .and_then(handlers::download_file);

    let check_permission = warp::path("api")
        .and(warp::path("files"))
        .and(warp::path("permission"))
        .and(warp::path::end())
        .and(warp::post())
        .and(warp::body::json())
        .and_then(handlers::check_permission);

    let routes = agent_info
        .or(list_directory)
        .or(get_file_info)
        .or(search_files)
        .or(download_file)
        .or(check_permission)
        .with(cors);

    warp::serve(routes)
        .run(([0, 0, 0, 0], 8081))
        .await;
}