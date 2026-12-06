mod commands;
mod exit;
mod failure;
mod git;
mod local_images;
mod output;

use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::commands::annotate::annotate;
use crate::commands::review::{PatchSource, review};
use crate::commands::wait::{parse_timeout, wait};
use crate::exit::Exit;
use crate::failure::Failure;
use crate::git::DiffBase;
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
    #[command(about = "File a unified diff for code review")]
    Review {
        #[arg(long, help = "What is under review, shown in the queue")]
        title: String,
        #[arg(
            long,
            value_name = "REF",
            conflicts_with = "patch",
            help = "Diff the working tree against its merge-base with REF instead of HEAD"
        )]
        base: Option<String>,
        #[arg(
            long,
            value_name = "FILE|-",
            help = "File this unified diff, read from FILE or from stdin for -, instead of running git"
        )]
        patch: Option<PathBuf>,
        #[arg(
            long,
            value_name = "FILE",
            help = "Markdown shown to the reviewer above the diff: what changed and why, where to start, what to look at closely"
        )]
        description_file: Option<PathBuf>,
        #[arg(
            default_value = ".",
            conflicts_with = "patch",
            help = "Directory in the repository to diff"
        )]
        dir: PathBuf,
    },
    #[command(about = "Wait for the decision on a filed session and print it")]
    Wait {
        #[arg(help = "The id that annotate or review printed")]
        id: String,
        #[arg(
            long,
            value_name = "DURATION",
            value_parser = parse_timeout,
            help = "Report the session as pending once this long has passed: seconds, or e.g. 30s, 5m; 0 asks once"
        )]
        timeout: Option<std::time::Duration>,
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
        Command::Review {
            title,
            base,
            patch,
            description_file,
            dir,
        } => review(
            title,
            patch_source(dir, base, patch),
            description_file.as_deref(),
        )
        .map(Output::Filed),
        Command::Wait { id, timeout } => wait(id, timeout).map(Output::Waited),
    };
    match outcome {
        Ok(output) => {
            println!("{}", output.render());
            output.exit_code()
        }
        Err(failure) => report(&failure),
    }
}

fn patch_source(dir: PathBuf, base: Option<String>, patch: Option<PathBuf>) -> PatchSource {
    match (base, patch) {
        (Some(_), Some(_)) => unreachable!("clap rejects --base together with --patch"),
        (None, Some(patch)) if patch.as_os_str() == "-" => PatchSource::Stdin,
        (None, Some(patch)) => PatchSource::File(patch),
        (Some(reference), None) => PatchSource::WorkingTree {
            dir,
            base: DiffBase::MergeBaseWith(reference),
        },
        (None, None) => PatchSource::WorkingTree {
            dir,
            base: DiffBase::Head,
        },
    }
}

fn report(failure: &Failure) -> Exit {
    eprintln!("obelus: {failure}");
    failure.exit_code()
}
