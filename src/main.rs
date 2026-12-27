mod app;
mod args;
mod lexer;

use app::App;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut i: [i32; 0] = [];

    App::new().run()
}
