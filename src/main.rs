//use tide::{Request, Response, StatusCode};

use soho_web_storage::html;
use soho_web_storage::tmpl;
use soho_web_storage::cgi;
use soho_web_storage::cgi::AppState;

#[async_std::main]
async fn main() -> tide::Result<()> {
    // Initialize application state
    let mut state: AppState = Default::default();
    cgi::users::state_init(&mut state).await?;

    // Create Tide app with state
    let mut app = tide::with_state(state);

    // Add logging middleware
    app.with(tide::log::LogMiddleware::new());

    html::init(&mut app)?;
    tmpl::example::init(&mut app);
    tmpl::db::init(&mut app);
    cgi::test::init(&mut app);
    cgi::mkdir::init(&mut app);
    cgi::users::init(&mut app);
    cgi::fstree::init(&mut app);
    cgi::upload::init(&mut app);
    cgi::storage::init(&mut app);
    cgi::download::init(&mut app);

    // Start server
    println!("Server listening on http://localhost:8080");
    println!("Available endpoints:");
    cgi::test::print_endpoints();
    cgi::mkdir::print_endpoints();
    cgi::users::print_endpoints();
    cgi::fstree::print_endpoints();
    cgi::upload::print_endpoints();
    cgi::storage::print_endpoints();
    cgi::download::print_endpoints();
    println!();
    println!("Try these endpoints:");
    println!("  GET  http://localhost:8080/backend/test/any/path/here");
    //println!("  POST http://localhost:8080/backend/test/another/path");
    //println!("       with body: EXAMPLE_DATA");
    println!("  GET  http://localhost:8080/backend/users");
    println!("  GET  http://localhost:8080/backend/storage/src");

    tide::log::start();
    app.listen("127.0.0.1:8080").await?;
    Ok(())
}

