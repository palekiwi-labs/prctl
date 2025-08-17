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
