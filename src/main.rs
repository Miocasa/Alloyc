mod app;
mod args;
mod lexical_analyzer;
mod syntax_analyzer;

use app::App;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    App::new().run()
}
