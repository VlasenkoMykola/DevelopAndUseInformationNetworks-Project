use std::fs;
use std::env;
use std::path::PathBuf;
//use serde::{Deserialize, Serialize};
use tide::{Request, Response, StatusCode};
use tide::Server;
use crate::cgi::AppState;

pub fn init(app: &mut Server<AppState>) {
    app.at("/backend/mkdir/*").get(mkdir_handler);
    app.at("/backend/mkdir/*").post(mkdir_handler);
}

pub fn print_endpoints() {
    println!("  GET    /backend/mkdir/* - mkdir dir at path");
    println!("  POST   /backend/mkdir/* - mkdir dir at path");
}

// ====================== storage handler ==============================

// Combined handler for both GET and POST requests
async fn mkdir_handler(req: Request<AppState>) -> tide::Result<Response> {
    match req.method() {
        tide::http::Method::Get => mkdir_handle_get(req).await,
        tide::http::Method::Post => mkdir_handle_post(req).await,
        _ => Ok(Response::new(StatusCode::MethodNotAllowed)),
    }
}

// Handle GET requests - return all stored key-value pairs
async fn mkdir_handle_get(req: Request<AppState>) -> tide::Result<Response> {
    response(&req).await
}

// Handle POST requests - store new key-value pairs and return all data
async fn mkdir_handle_post(req: Request<AppState>) -> tide::Result<Response> {
    response(&req).await
}

//const DOWNLOAD_ROOT: &str =".";
async fn response(req: &Request<AppState>) -> tide::Result<Response> {
    let path_suffix = req
        .url()
        .path()
        .strip_prefix("/backend/mkdir/")
        .unwrap_or("");
        //.to_string();

    let mut path = PathBuf::new();
    let storage_root = env::var("STORAGE_ROOT").unwrap_or(".".to_string());
    path.push(storage_root);
    path.push(path_suffix);

    let result = fs::create_dir_all(&path);
    let response =
	if result.is_ok() {
	    Response::builder(StatusCode::Ok)
		.body(format!("folder {} created successfully.", path.to_string_lossy()))
		.build()
	} else {
	    Response::builder(StatusCode::InternalServerError)
		.body(format!("Error 500. mkdir {}: {}.", path.to_string_lossy(), result.unwrap_err()))
		.build()
	};
    Ok(response)
}

