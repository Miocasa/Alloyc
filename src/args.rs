use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "alloyc")]
pub struct Cli {
    /// source files
    #[cfg(not(debug_assertions))]
    #[arg(required = true)]
    inputs: String,

    /// source files
    #[cfg(debug_assertions)]
    #[arg(default_value = "src/main.alo")]
    pub input: String,

    /// Output file
    #[arg(short, long, default_value = "a.out")]
    pub output: String,
}
