use tide::{Request, Response, StatusCode};
use tide::Server;
use crate::cgi::AppState;
//use crate::fstree::FstreeDB;
use crate::fstree::fstree_db;

pub fn init(app: &mut Server<AppState>) {
    app.at("/backend/fstree").get(storage_handler);
    app.at("/backend/fstree").post(storage_handler);
}

pub fn print_endpoints() {
    println!("  GET    /backend/fstree - json of STORAGE_ROOT tree");
    println!("  POST   /backend/fstree - json of STORAGE_ROOT tree");
}

// ====================== storage handler ==============================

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
fn response(_req: &Request<AppState>) -> tide::Result<Response> {
    let response_data = fstree_db()?;
    let response = Response::builder(StatusCode::Ok)
        .body(tide::Body::from_json(&response_data)?)
        .content_type(tide::http::mime::JSON)
        .build();

    Ok(response)
}

// ======================  ==============================

//================================================================

