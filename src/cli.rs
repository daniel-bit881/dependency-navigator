use clap::{App, Arg};
use log::info;

pub fn run_app(args: Vec<String>) -> Result<(), reqwest::Error> {
    info!("Dependency Navigator started");
    let matches = App::new("Dependency Navigator")
        .version("0.1.0")
        .author("Your Name")
        .about("Analyzes and visualizes complex dependency graphs")
        .get_matches_from(args)
;
    // TODO: Implement CLI logic
    Ok(())
}