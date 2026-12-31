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
    #[arg(default_value = "src/main.aly")]
    pub input: String,

    /// include comments from .aly source files to translated C files
    #[arg(short, long, default_value = "false")]
    pub include_comments: bool,

    /// print all parsed tokens
    #[arg(short, long, default_value = "false")]
    pub debug_print_tokens: bool,

    /// Output file
    #[arg(short, long, default_value = "a.out")]
    pub output: String,
}
