pub mod download;
pub mod fstree;
pub mod storage;
pub mod test;
pub mod users;
pub mod mkdir;
pub mod upload;

use std::collections::HashMap;
use std::sync::Arc;
use async_std::sync::Mutex;

use crate::cgi::users::User;

// Application state to store our data in memory
#[derive(Debug, Default, Clone)]
pub struct AppState {
    pub storage: Arc<Mutex<HashMap<String, String>>>,
    pub users: Arc<Mutex<HashMap<u64, User>>>,
}

