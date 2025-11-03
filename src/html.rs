use tide::Server;
use crate::cgi::AppState;

pub fn init(app: &mut Server<AppState>) -> tide::Result<()> {
    // app.at("/index.html").serve_file("./static/index.html")?;
    app.at("/").serve_file("./static/index.html")?;
    app.at("/").serve_dir("./static")?;
    Ok(())
}
