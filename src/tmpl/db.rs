//use askama::Text;
use askama::Template;
use askama_tide::into_response;

#[derive(Template)]
#[template(path = "js/db")]
struct FrontdbTemplate {
    json_data: String,
}

use serde_json;
use tide::Server;
use tide::{Request, Result, Response};
use crate::cgi::AppState;
use crate::fstree::fstree_db;

pub fn init(app: &mut Server<AppState>) {
    app.at("/js/db.js").get(frontdb);
}

/*
async fn frontdb_old_version(_req: Request<AppState>) -> Result<FrontdbTemplate> {
    let db = fstree_db().unwrap();
    let json_data = serde_json::to_string_pretty(&db).unwrap();
    Ok(FrontdbTemplate {
        json_data,
    })
}
*/

async fn frontdb(_req: Request<AppState>) -> Result<Response> {
    let db = fstree_db().unwrap();
    let json_data = serde_json::to_string_pretty(&db).unwrap();
    let template = FrontdbTemplate {
        json_data,
    };
    let mut response = into_response(&template);
    response.set_content_type("text/javascript");
    Ok(response)
}
