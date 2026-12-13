mod cli_if;
mod storage;

use clap::Parser;
use cli_if::{Cli, Command};
use storage::{Snippet, load_snippet, save_snippet};

fn main() -> anyhow::Result<()> {
    let args = Cli::parse();
    let mut snippets = load_snippet()?;

    match args.command {
        Command::Add {
            name,
            tag,
            description,
        } => {
            if snippets.iter().all(|s| s.name != name) {
                let snip = Snippet {
                    id: snippets.iter().map(|s| s.id).max().unwrap_or(0) + 1,
                    name,
                    tag,
                    description,
                };
                let clone_name = snip.name.clone();
                snippets.push(snip);
                save_snippet(snippets)?;
                println!("Snippet '{}' added.", clone_name);
            } else {
                println!("Snippet '{}' already exists!", name);
            }
            Ok(())
        }
        Command::Search(args) => {
            if args.show_all {
                if snippets.is_empty() {
                    println!("No snippets saved yet.");
                } else {
                    for snip in &snippets {
                        print_snip(snip);
                    }
                }
            }
            if let Some(snip_name) = args.name {
                let snip = snippets
                    .iter()
                    .find(|s| s.name.to_lowercase() == snip_name.to_lowercase());
                if let Some(snip) = snip {
                    print_snip(snip);
                } else {
                    println!("There is no snippet for this command.");
                }
            }
            if let Some(snip_descr) = args.text {
                let snips = snippets
                    .iter()
                    .filter(|s| {
                        s.description
                            .to_lowercase()
                            .contains(&snip_descr.to_lowercase())
                    })
                    .collect::<Vec<&Snippet>>();
                if !snips.is_empty() {
                    for snip in snips {
                        print_snip(snip);
                    }
                } else {
                    println!("There is no snippet for this description text.");
                }
            }
            Ok(())
        }
        Command::Remove { name } => {
            let old_len = snippets.len();
            snippets.retain(|s| s.name != name);
            if old_len == snippets.len() {
                println!("Snippet with name '{}' is not found", name);
            } else {
                save_snippet(snippets)?;
                println!("Snippet '{}' removed.", name);
            }
            Ok(())
        }
    }
}

fn print_snip(snip: &Snippet) {
    println!(
        "{}. {} | tags: {}\t{}",
        snip.id,
        snip.name,
        snip.tag.join(", "),
        snip.description
    );
}
