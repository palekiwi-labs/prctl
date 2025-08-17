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
mod tests {
    use super::*;

    #[test]
    fn test_github_url_parsing_with_correct_urls() {
        let test_cases = vec![
            ("https://github.com/palekiwi-labs/prctl.git", "palekiwi-labs", "prctl"),
            ("https://github.com/palekiwi-labs/prctl", "palekiwi-labs", "prctl"),
            ("git@github.com:palekiwi-labs/prctl.git", "palekiwi-labs", "prctl"),
        ];

        for (url_str, expected_owner, expected_name) in test_cases {
            let url = gix::Url::try_from(url_str).unwrap();
            let result = GitHubRepo::from_url(&url);
            
            let repo = result.unwrap_or_else(|_| panic!("Should parse: {}", url_str));
            assert_eq!(repo.owner, expected_owner);
            assert_eq!(repo.name, expected_name);
        }
    }

    #[test]
    fn test_github_url_parsing_with_incorrect_urls() {
        let url_str = "https://github.com/onlyowner";

        let url = gix::Url::try_from(url_str).unwrap();
        let result = GitHubRepo::from_url(&url);

        assert!(result.is_err(), "Should fail: {}", url_str);
    }

    #[test]
    fn test_github_url_parsing_with_non_github_urls() {
        let url_str = "https://gitlab.com/owner/name";

        let url = gix::Url::try_from(url_str).unwrap();
        let result = GitHubRepo::from_url(&url);

        assert_eq!(result.unwrap_err().to_string(), "Not a GitHub URL");
    }
}
