use std::env;
use std::path::PathBuf;
//use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use tide::{Request, Response, StatusCode};
use tide::Server;
use crate::cgi::AppState;
use crate::fs::PathInfo;
use crate::fs::dirlist;

pub fn init(app: &mut Server<AppState>) {
    app.at("/backend/storage/*").get(storage_handler);
    app.at("/backend/storage/*").post(storage_handler);
}

pub fn print_endpoints() {
    println!("  GET    /backend/storage/* - List storage");
    println!("  POST   /backend/storage/* - List storage");
}

// ====================== storage handler ==============================

// Data structure to store our key-value pairs and URL information
#[derive(Debug, Serialize, Deserialize, Clone)]
struct StorageResponse {
    path: PathBuf,
    stat: PathInfo,
    list: Vec<PathInfo>,
}

// Combined handler for both GET and POST requests
async fn storage_handler(req: Request<AppState>) -> tide::Result<Response> {
    match req.method() {
        tide::http::Method::Get => storage_handle_get(req).await,
        tide::http::Method::Post => storage_handle_post(req).await,
        _ => Ok(Response::new(StatusCode::MethodNotAllowed)),
    }
}

// Handle GET requests - return all stored key-value pairs
async fn storage_handle_get(req: Request<AppState>) -> tide::Result<Response> {
    response(&req)
}

// Handle POST requests - store new key-value pairs and return all data
async fn storage_handle_post(req: Request<AppState>) -> tide::Result<Response> {
    response(&req)
}

//const STORAGE_ROOT: &str =".";
fn response(req: &Request<AppState>) -> tide::Result<Response> {
    let path_suffix = req
        .url()
        .path()
        .strip_prefix("/backend/storage/")
        .unwrap_or("");
        //.to_string();

    let mut path = PathBuf::new();
    let storage_root = env::var("STORAGE_ROOT").unwrap_or(".".to_string());
    path.push(storage_root);
    path.push(path_suffix);

    let stat = PathInfo::new(path.clone());
    let mut list = Vec::<PathInfo>::new();
    if let PathInfo::Exists(ref info) = stat {
	if info.stat.is_dir {
	    dirlist(&path, &mut list)?;
	}
    }

    let response_data = StorageResponse {
        path,
	stat,
	list,
    };
    let response = Response::builder(StatusCode::Ok)
        .body(tide::Body::from_json(&response_data)?)
        .content_type(tide::http::mime::JSON)
        .build();

    Ok(response)
}

// ======================  ==============================
/*
    // Parse JSON body from request
    let body_data: HashMap<String, String> = match req.body_json().await {
        Ok(data) => data,
        Err(_) => {
            return Ok(Response::builder(StatusCode::BadRequest)
                .body(tide::Body::from_string("Invalid JSON in request body".to_string()))
                .build());
        }
    };

    //let state = req.state();
    //let local_storage = state.storage.lock().await;

    // Update storage with new data
    let state = req.state();
    {
        let mut local_storage = state.storage.lock().await;
        for (key, value) in body_data {
            local_storage.insert(key, value);
        }
    }

    // Get updated storage data
    //let local_storage = state.storage.lock().await;
    let response_data = StorageResponse {
        url,
        //data: local_storage.clone(),
        method,
    };
*/
