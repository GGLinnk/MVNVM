#![forbid(unsafe_code)]

mod application;
mod cli;
mod constants;

fn main() {
    let exit_code = match application::run() {
        Ok(exit_code) => exit_code,
        Err(error) => {
            eprintln!("error: {error:#}");
            constants::FAILURE_EXIT_CODE
        }
    };

    std::process::exit(exit_code);
}
