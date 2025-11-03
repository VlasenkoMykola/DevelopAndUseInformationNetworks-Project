use askama::Template;

#[derive(Template)]
#[template(path = "example.html")]
struct ExampleTemplate<'a> {
    title: &'a str,
    heading: &'a str,
    now: String,
}

use tide::Server;
use tide::{Request, Result};
use crate::cgi::AppState;

pub fn init(app: &mut Server<AppState>) {
    app.at("/tmpl").get(example);
}

async fn example(_req: Request<AppState>) -> Result<ExampleTemplate<'static>> {
    let now = chrono::Utc::now().to_string();
    Ok(ExampleTemplate {
        title: "Home",
        heading: "Hello from Askama!",
        now,
    })
}
