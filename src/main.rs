use project_manager::init::init;
use project_manager::terminal::cli;

fn main() {
    if let Err(e) = init() {
        eprintln!("Initialization error: {}", e);
    }
    cli();
}
