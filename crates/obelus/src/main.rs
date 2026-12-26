mod commands;
mod exit;
mod failure;
mod git;
mod local_images;
mod output;

use std::path::PathBuf;
use std::time::Duration;

use clap::{Parser, Subcommand};
use obelus_protocol::{SessionId, Title};

use crate::commands::annotate::annotate;
use crate::commands::review::{ReviewArgs, review};
use crate::commands::wait::{parse_timeout, wait};
use crate::exit::Exit;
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
        title: Title,
        file: PathBuf,
    },
    #[command(about = "File a unified diff for code review")]
    Review(ReviewArgs),
    #[command(about = "Wait for the decision on a filed session and print it")]
    Wait {
        #[arg(help = "The id that annotate or review printed")]
        id: SessionId,
        #[arg(
            long,
            value_name = "DURATION",
            value_parser = parse_timeout,
            help = "Report the session as pending once this long has passed: seconds, or e.g. 30s, 5m; 0 asks once"
        )]
        timeout: Option<Duration>,
    },
}

fn main() -> Exit {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if error.use_stderr() => {
            let _ = error.print();
            return Exit::Local;
        }
        Err(informational) => {
            let _ = informational.print();
            return Exit::Success;
        }
    };
    let outcome = match cli.command {
        Command::Annotate { title, file } => annotate(title, &file).map(Output::Filed),
        Command::Review(args) => review(args).map(Output::Filed),
        Command::Wait { id, timeout } => wait(id, timeout).map(Output::from),
    };
    match outcome {
        Ok(output) => {
            println!("{}", output.render());
            output.exit_code()
        }
        Err(failure) => {
            eprintln!("obelus: {failure}");
            failure.exit_code()
        }
    }
}
