mod commands;
mod exit;
mod failure;
mod git;
mod output;

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::commands::annotate::annotate;
use crate::exit::Exit;
use crate::failure::Failure;
use crate::output::Output;

#[derive(Parser)]
#[command(
    name = "obelus",
    version,
    about = "File work for review in the obelus queue"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "File a markdown or plain text document for annotation")]
    Annotate {
        #[arg(long, help = "What is under review, shown in the queue")]
        title: String,
        file: PathBuf,
    },
}

fn main() -> Exit {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if error.use_stderr() => {
            let _ = error.print();
            return Exit::Usage;
        }
        Err(informational) => {
            let _ = informational.print();
            return Exit::Success;
        }
    };
    let outcome = match cli.command {
        Command::Annotate { title, file } => annotate(title, &file).map(Output::Filed),
    };
    match outcome {
        Ok(output) => {
            println!("{}", output.render());
            output.exit_code()
        }
        Err(failure) => report(&failure),
    }
}

fn report(failure: &Failure) -> Exit {
    eprintln!("obelus: {failure}");
    failure.exit_code()
}
