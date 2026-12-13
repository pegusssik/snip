use serde::{Deserialize, Serialize};
use std::fs;
use std::io;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snippet {
    pub id: u16,
    pub name: String,
    pub tag: Vec<String>,
    pub description: String,
}

pub fn load_snippet() -> anyhow::Result<Vec<Snippet>> {
    match fs::read_to_string("snippet.json") {
        Ok(text) => {
            if text.trim().is_empty() {
                Ok(Vec::new())
            } else {
                Ok(serde_json::from_str(&text)?)
            }
        }
        Err(err) => {
            if let io::ErrorKind::NotFound = err.kind() {
                Ok(Vec::new())
            } else {
                Err(err.into())
            }
        }
    }
}

pub fn save_snippet(snippet_list: Vec<Snippet>) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(&snippet_list)?;
    fs::write("snippet.json", json)?;
    Ok(())
}
