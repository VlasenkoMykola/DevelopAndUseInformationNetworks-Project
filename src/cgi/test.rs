use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tide::{Request, Response, StatusCode};
use tide::Server;
use crate::cgi::AppState;

pub fn init(app: &mut Server<AppState>) {
    // Define routes
    //app.at("/backend/test/*").get(test_handler);
    //app.at("/backend/test/*").post(test_handler);
    app.at("/backend/test/*")
        .get(test_handler_get)
        .post(test_handler_post)
        .put(test_handler_put)
        .delete(test_handler_delete)
        .patch(test_handler_patch)
        .head(test_handler_head)
        .options(test_handler_options);
}

pub fn print_endpoints() {
    println!("  GET    /backend/test/* - Echo request data");
    println!("  POST   /backend/test/* - Echo POST with body");
    println!("  PUT    /backend/test/* - Echo PUT requests");
    println!("  DELETE /backend/test/* - Echo DELETE requests");
    println!("  PATCH  /backend/test/* - Echo PATCH requests");
    println!("  HEAD   /backend/test/* - Echo HEAD requests");
    println!("  OPTIONS /backend/test/* - Handle OPTIONS requests");
}


// ====================== test handler ==============================

// Data structure to store our key-value pairs and URL information
#[derive(Debug, Serialize, Deserialize, Clone)]
struct TestResponse {
    method: String,
    url: String,
    path_suffix: String,
    query_params: HashMap<String, String>,
    headers: HashMap<String, String>,
    body: Option<serde_json::Value>,
    state: HashMap<String, String>,
    message: String,
}

/*
// Combined handler for all request types
async fn test_handler(req: Request<AppState>) -> tide::Result<Response> {
    
    match req.method() {
        tide::http::Method::Get => test_handler_get(req).await,
        tide::http::Method::Post => test_handler_post(req).await,
        tide::http::Method::Put => test_handler_put(req).await,
        tide::http::Method::Delete => test_handler_delete(req).await,
        tide::http::Method::Patch => test_handler_patch(req).await,
        tide::http::Method::Head => test_handler_head(req).await,
        tide::http::Method::Options => test_handler_options(req).await,
	// --- not covered
	// |     Acl,
	// |     BaselineControl,
	// |     Bind,
	// |     Checkin,
	// |     Checkout,
        _ => Ok(Response::new(StatusCode::MethodNotAllowed)),
    }
}
*/

fn ok_response(response_data: &TestResponse) -> tide::Result<Response> {
    /*
    let mut response = Response::new(StatusCode::Ok);
    response.set_body(tide::Body::from_json(response_data)?);
    response.set_content_type("application/json");
    */
    let response = Response::builder(StatusCode::Ok)
        .body(tide::Body::from_json(response_data)?)
        .content_type(tide::http::mime::JSON)
        .build();

    Ok(response)
}


// Helper function to create base response data
async fn create_base_response(req: &Request<AppState>, method: &str, message: &str) -> TestResponse {

    let path_suffix = req
        .url()
        .path()
        .strip_prefix("/test/")
        .unwrap_or("")
        .to_string();

    let query_params: HashMap<String, String> = req
        .url()
        .query_pairs()
        .into_owned()
        .collect();

    let headers: HashMap<String, String> = req
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();

    let state = req.state();
    let local_storage = state.storage.lock().await;

    TestResponse {
        method: method.to_string(),
	url: req.url().to_string(),
        path_suffix,
        query_params,
        headers,
        body: None,
        state: local_storage.clone(),
        message: message.to_string(),
    }
}



// Handle GET requests - return all stored key-value pairs
async fn test_handler_get(req: Request<AppState>) -> tide::Result<Response> {
    let response_data = create_base_response(&req, "GET", "Processed GET request").await;
    ok_response(&response_data)
}

// Handle POST requests - store new key-value pairs and return all data
async fn test_handler_post(mut req: Request<AppState>) -> tide::Result<Response> {

    let mut response_data = create_base_response(&req, "POST", "Processed POST request").await;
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
    // Update test with new data
    let state = req.state();
    {
        let mut local_storage = state.storage.lock().await;
        for (key, value) in body_data {
            local_storage.insert(key, value);
        }
    }
    */
    let body: Option<serde_json::Value> = req.body_json().await.ok();
    response_data.body = body;

    ok_response(&response_data)
}

// PUT handler - for updates
async fn test_handler_put(mut req: Request<AppState>) -> tide::Result<Response> {
    let body: Option<serde_json::Value> = req.body_json().await.ok();
    
    let mut response_data = create_base_response(&req, "PUT", "Processed PUT request").await;
    response_data.body = body;
    ok_response(&response_data)
}

// DELETE handler
async fn test_handler_delete(req: Request<AppState>) -> tide::Result<Response> {
    let response_data = create_base_response(&req, "DELETE", "Processed DELETE request").await;
    ok_response(&response_data)
}

// PATCH handler - for partial updates
async fn test_handler_patch(mut req: Request<AppState>) -> tide::Result<Response> {
    let body: Option<serde_json::Value> = req.body_json().await.ok();
    
    let mut response_data = create_base_response(&req, "PATCH", "Processed PATCH request").await;
    response_data.body = body;

    ok_response(&response_data)
}

// HEAD handler - same as GET but without body
async fn test_handler_head(req: Request<AppState>) -> tide::Result<Response> {
    let response_data = create_base_response(&req, "HEAD", "Processed HEAD request").await;

    ok_response(&response_data)
}

// OPTIONS handler - for CORS preflight
async fn test_handler_options(req: Request<AppState>) -> tide::Result<Response> {
    let response_data = create_base_response(&req, "OPTIONS", "Processed OPTIONS request").await;

    let mut response = Response::new(StatusCode::Ok);
    response.set_body(tide::Body::from_json(&response_data)?);
    response.set_content_type("application/json");
    response.insert_header("Access-Control-Allow-Methods", "GET, POST, PUT, DELETE, PATCH, HEAD, OPTIONS");
    response.insert_header("Access-Control-Allow-Headers", "Content-Type");

    Ok(response)
}


#[cfg(test)]
mod tests {
    use super::*;
    use tide::http::{Method, Request, Url};

    #[async_std::test]
    async fn test_test_handler() {
        let req = Request::new(
            Method::Get,
            Url::parse("http://localhost:8080/test/hello-world?param1=value1&param2=value2").unwrap(),
        );
        
        let response = test_handler_get(req.into()).await.unwrap();
        assert_eq!(response.status(), 200);
    }
}
