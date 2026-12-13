# snip

A lightweight CLI utility written in Rust for local storage and fast searching of commands and snippets.

## Features

* **Add snippets (`add`)** — save a command with a unique name, tags, and description.
* **Search (`search`)** — search by exact name, case-insensitive substring in the description, or list all saved entries.
* **Remove (`remove`)** — delete a snippet by its exact name.
* **Local JSON storage** — automatically persists data to a pretty-printed `snippet.json` file.

## Tech Stack

* `clap` (`derive`) — declarative CLI argument and subcommand parsing.
* `serde` / `serde_json` — JSON serialization and deserialization.
* `anyhow` — clean application-level error handling.

## Installation & Build

```bash
git clone https://github.com/pegusssik/snip
cd snip
cargo build --release
```

The compiled binary will be located at `target/release/snip` (`snip.exe` on Windows).

## Usage

### Add a snippet

```bash
snip add -n "docker-build" -t "docker build" -d "Build a local Docker image"
```

### Search and list

```bash
# List all saved snippets
snip search -A

# Search by exact name
snip search -n "docker-build"

# Search by keyword in description
snip search -t "image"
```

### Remove a snippet

```bash
snip remove -n "docker-build"
```
