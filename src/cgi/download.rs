use std::env;
use std::path::PathBuf;
//use serde::{Deserialize, Serialize};
use tide::{Request, Response, StatusCode};
use tide::Server;
use tide::Body;
use crate::cgi::AppState;
use crate::fs::PathInfo;
//use crate::fs::dirlist;

pub fn init(app: &mut Server<AppState>) {
    app.at("/backend/download/*").get(download_handler);
    app.at("/backend/download/*").post(download_handler);
}

pub fn print_endpoints() {
    println!("  GET    /backend/download/* - download file at path");
    println!("  POST   /backend/download/* - download file at path");
}

// ====================== storage handler ==============================

// Combined handler for both GET and POST requests
async fn download_handler(req: Request<AppState>) -> tide::Result<Response> {
    match req.method() {
        tide::http::Method::Get => download_handle_get(req).await,
        tide::http::Method::Post => download_handle_post(req).await,
        _ => Ok(Response::new(StatusCode::MethodNotAllowed)),
    }
}

// Handle GET requests - return all stored key-value pairs
async fn download_handle_get(req: Request<AppState>) -> tide::Result<Response> {
    response(&req).await
}

// Handle POST requests - store new key-value pairs and return all data
async fn download_handle_post(req: Request<AppState>) -> tide::Result<Response> {
    response(&req).await
}

//const DOWNLOAD_ROOT: &str =".";
async fn response(req: &Request<AppState>) -> tide::Result<Response> {
    let path_suffix = req
        .url()
        .path()
        .strip_prefix("/backend/download/")
        .unwrap_or("");
        //.to_string();

    let mut path = PathBuf::new();
    let storage_root = env::var("STORAGE_ROOT").unwrap_or(".".to_string());
    path.push(storage_root);
    path.push(path_suffix);

    let stat = PathInfo::new(path.clone());
    //let mut list = Vec::<PathInfo>::new();



    let response =
	if let PathInfo::Exists(ref _info) = stat {
	    /*
	    if info.stat.is_dir {
	    dirlist(&path, &mut list)?;
	}
	     */
	    Response::builder(StatusCode::Ok)
		.body(Body::from_file(&path).await?)
		.build()
	    /*
	    let mut res = Response::new(StatusCode::Ok);
	    res.set_body(Body::from_file(&path).await?);
	    res
	    */
	} else {
	    Response::builder(StatusCode::NotFound)
		.body("Error 404. File not found.")
		.build()
	};
    Ok(response)
}

