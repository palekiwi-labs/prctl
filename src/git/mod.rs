use gix::{Url, bstr::ByteSlice, remote::Direction};
use std::{env, path::PathBuf};

#[derive(Debug)]
pub struct GitHubRepo {
    pub owner: String,
    pub name: String,
}

impl GitHubRepo {
    pub fn from_path(path: Option<PathBuf>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.unwrap_or_else(|| env::current_dir().unwrap());

        let repo = gix::discover(path)?;

        let remote_name = repo
            .remote_default_name(Direction::Fetch)
            .ok_or("No default remote found")?;

        let remote = repo.find_remote(&*remote_name)?;

        let url = remote
            .url(gix::remote::Direction::Fetch)
            .ok_or("No fetch URL found")?;

        Self::from_url(url)
    }

    pub fn from_url(url: &Url) -> Result<Self, Box<dyn std::error::Error>> {
        let host = url.host().ok_or("URL has no host")?;
        if host != "github.com" {
            return Err("Not a GitHub URL".into());
        }

        let path = url.path.to_str()?.trim_start_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);

        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() != 2 {
            return Err("Invalid GitHub repository path".into());
        }

        Ok(GitHubRepo {
            owner: parts[0].to_string(),
            name: parts[1].to_string(),
        })
    }
}

#[cfg(test)]
mod tests;
