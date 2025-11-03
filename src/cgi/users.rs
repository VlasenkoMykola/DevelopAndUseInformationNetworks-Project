use serde::{Deserialize, Serialize};
use std::collections::hash_map::Entry;
use tide::{Request, Response, StatusCode};
use tide::Server;
use std::io::ErrorKind;

use crate::cgi::AppState;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Option<u64>,
    pub name: String,
    pub email: String,
}

pub async fn state_init(state: &mut AppState) -> tide::Result<()> {
    // Pre-populate with some users
    {
        //let mut users = state.users.write().await;
        let mut users = state.users.lock().await;

        users.insert(1, User {
            id: Some(1),
            name: "alice".to_string(),
            email: "alice@example.com".to_string(),
        });
        users.insert(2, User {
            id: Some(2),
            name: "bob".to_string(),
            email: "bob@example.com".to_string(),
        });
        users.insert(3, User {
            id: Some(2),
            name: "kolya".to_string(),
            email: "kolya@example.com".to_string(),
        });
    }
    Ok(())
}

pub fn init(app: &mut Server<AppState>) {
    // REST API endpoints for user management
    app.at("/backend/users")
        .get(list_users)
        .post(create_user);

    app.at("/backend/users/:id")
        .get(get_user)
        .put(update_user)
        .delete(delete_user);

}

pub fn print_endpoints() {
    println!("  GET    /backend/users - List all users");
    println!("  POST   /backend/users - Create new user");
    println!("  GET    /backend/users/:id - Get user by ID");
    println!("  PUT    /backend/users/:id - Update user");
    println!("  DELETE /backend/users/:id - Delete user");
}

// REST API handlers for user management

// GET /users - List all users
async fn list_users(req: Request<AppState>) -> tide::Result<Response> {
    let state = req.state();
    let users = state.users.lock().await;
    
    let users_vec: Vec<&User> = users.values().collect();
    
    let mut response = Response::new(StatusCode::Ok);
    response.set_body(tide::Body::from_json(&users_vec)?);
    response.set_content_type("application/json");
    
    Ok(response)
}

// POST /users - Create new user
async fn create_user(mut req: Request<AppState>) -> tide::Result<Response> {
    let user: User = get_user_obj(&mut req).await?;

    let state = req.state();
    let mut users = state.users.lock().await;
    
    let new_id = users.keys().max().unwrap_or(&0) + 1;
    let mut user_with_id = user;
    user_with_id.id = Some(new_id);
    
    users.insert(new_id, user_with_id.clone());
    
    let mut response = Response::new(StatusCode::Created);
    response.set_body(tide::Body::from_json(&user_with_id)?);
    response.set_content_type("application/json");
    
    Ok(response)
}
/*
*/

// GET /users/:id - Get user by ID
async fn get_user(req: Request<AppState>) -> tide::Result<Response> {
    let id: u64 = req.param("id")?.parse().map_err(|_| {
        tide::Error::new(StatusCode::BadRequest,
			 std::io::Error::new(ErrorKind::Other, "Invalid user ID"))
    })?;

    let state = req.state();
    let users = state.users.lock().await;
    
    match users.get(&id) {
        Some(user) => {
            let mut response = Response::new(StatusCode::Ok);
            response.set_body(tide::Body::from_json(&user)?);
            response.set_content_type("application/json");
            Ok(response)
        }
        None => {
            let mut response = Response::new(StatusCode::NotFound);
            response.set_body(tide::Body::from_json(&serde_json::json!({
                "error": "User not found"
            }))?);
            response.set_content_type("application/json");
            Ok(response)
        }
    }
}

// PUT /users/:id - Update user
async fn update_user(mut req: Request<AppState>) -> tide::Result<Response> {
    let id = get_user_id(&req)?;
    let updated_user: User = get_user_obj(&mut req).await?;

    let state = req.state();
    let mut users = state.users.lock().await;
    
    if let Entry::Occupied(mut e) = users.entry(id) {
        let mut user_with_id = updated_user;
        user_with_id.id = Some(id);
	e.insert(user_with_id.clone());

        let mut response = Response::new(StatusCode::Ok);
        response.set_body(tide::Body::from_json(&user_with_id)?);
        response.set_content_type("application/json");
        Ok(response)
    } else {
        let mut response = Response::new(StatusCode::NotFound);
        response.set_body(tide::Body::from_json(&serde_json::json!({
            "error": "User not found"
        }))?);
        response.set_content_type("application/json");
        Ok(response)
    }
}

// DELETE /users/:id - Delete user
async fn delete_user(req: Request<AppState>) -> tide::Result<Response> {
    let id = get_user_id(&req)?;
    let state = req.state();
    let mut users = state.users.lock().await;
    
    match users.remove(&id) {
        Some(deleted_user) => {
            let mut response = Response::new(StatusCode::Ok);
            response.set_body(tide::Body::from_json(&serde_json::json!({
                "message": "User deleted successfully",
                "user": deleted_user
            }))?);
            response.set_content_type("application/json");
            Ok(response)
        }
        None => {
            let mut response = Response::new(StatusCode::NotFound);
            response.set_body(tide::Body::from_json(&serde_json::json!({
                "error": "User not found"
            }))?);
            response.set_content_type("application/json");
            Ok(response)
        }
    }
}

fn get_user_id(req: &Request<AppState>) -> tide::Result<u64> {
    let id: u64 = req.param("id")?.parse().map_err(|_| {
        tide::Error::new(StatusCode::BadRequest,
			 std::io::Error::new(ErrorKind::Other, "Invalid user ID"))
    })?;
    Ok(id)
}

async fn get_user_obj(req: &mut Request<AppState>) -> tide::Result<User> {
    /*
    let user: User = req.body_json().await.map_err(|e| {
        tide::Error::new(StatusCode::BadRequest, e)
    })?;
     */
    let user: User = req.body_json().await?;
    Ok(user)
}
