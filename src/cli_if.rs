use clap::{Args, Parser, Subcommand};

/// Tool for store and finds utilities and commands snippets
#[derive(Parser, Debug)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Add {
        /// Specify command name
        #[arg(short, long)]
        name: String,

        /// Specify command tags (with spaces and without '-' symbol, e.g. t1 t2 t3)
        #[arg(short, long, value_delimiter = ' ', default_value = "-")]
        tag: Vec<String>,

        /// Add desription for command
        #[arg(short, long, default_value = "-")]
        description: String,
    },
    Search(Search),
    Remove {
        /// Remove snippet
        #[arg(short, long)]
        name: String,
    },
}

#[derive(Args, Debug)]
#[group(required = true, multiple = false)]
pub struct Search {
    /// Find by command name
    #[arg(short, long)]
    pub name: Option<String>,

    /// Find by text in command description
    #[arg(short, long)]
    pub text: Option<String>,

    /// Show all snippets
    #[arg(short = 'A', long = "all")]
    pub show_all: bool,
}
