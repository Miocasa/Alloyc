mod app;
mod args;
mod lexer;

use app::App;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    App::new().run()
}
