use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "alloyc")]
pub struct Cli {
    /// source files
    #[arg(required = true)]
    inputs: Vec<String>,

    /// Output file
    #[arg(short, long, default_value = "a.out")]
    output: String,
}
