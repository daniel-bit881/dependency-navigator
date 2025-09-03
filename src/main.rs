use std::env;

mod cli;
mod graph;
mod resolver;

fn main() -> Result<(), reqwest::Error> {
    let args: Vec<String> = env::args().collect();
    cli::run_app(args)
}