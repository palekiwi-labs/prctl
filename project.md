# prctl - GitHub PR Control CLI Tool

*A Rust CLI utility for comprehensive GitHub Pull Request management*

## Project Purpose

`prctl` is the core engine for GitHub Pull Request operations, designed to consolidate PR workflows that are currently scattered across different tools and scripts. It serves as a single source of truth for GitHub API interactions, caching, and data processing.

**Primary Goals:**
- Eliminate duplicated GitHub API logic across terminal scripts and editor integrations
- Provide efficient caching and offline capability for PR data
- Enable advanced PR relationship analysis and navigation
- Serve as a foundation for higher-level tools (TUI applications, editor plugins)

## Core Features

### Essential Operations
- **List PRs** - Query open PRs with flexible filtering (repo, author, status, labels)
- **PR Details** - Display comprehensive information for selected PRs
- **Label Management** - Toggle PR labels programmatically
- **Comment Operations** - Post comments and view comment threads
- **Branch Operations** - Update base branches (equivalent to GitHub's "Update branch" button)

### Advanced Features
- **Dependency Tree Analysis** - Compute and display PR branch relationships in tree format
- **Smart Caching** - Efficient local cache with configurable invalidation strategies
- **Batch Operations** - Handle multiple PRs efficiently while respecting API rate limits
- **Flexible Output** - JSON, formatted text, or custom templates for different consumers

## Architecture Principles

### Modularity First
- CLI-only focus with clean command structure
- Stateless command execution (state lives in persistent cache)
- Well-defined interfaces for external tool integration
- Clear separation between API client, cache management, and command logic

### Data Management
- **Persistent Cache** - Local storage for GitHub API responses and computed relationships
- **Configuration** - Repository settings, authentication, user preferences
- **Smart Invalidation** - Time-based and event-driven cache refresh strategies

### Storage Strategy
- **Initial Implementation** - JSON files for simplicity and debuggability
- **Future Consideration** - SQLite for complex relationship queries and performance
- **Shared Access** - Cache designed for concurrent read access by multiple tools

## Command Structure (Planned)

```bash
# Core PR operations
prctl list [--repo <repo>] [--author <author>] [--status <status>]
prctl show <pr-number> [--repo <repo>]
prctl labels <pr-number> [--add <label>] [--remove <label>]
prctl comment <pr-number> [--message <text>] [--file <path>]

# Branch management
prctl update-base <pr-number> [--repo <repo>]
prctl checkout <pr-number> [--repo <repo>]

# Relationship analysis
prctl deps [--format tree|json] [--repo <repo>]
prctl deps <pr-number> [--parents] [--children]

# Cache management
prctl refresh [--repo <repo>] [--force]
prctl cache [--status] [--clear]

# Configuration
prctl config [--list] [--set <key=value>] [--repo <repo>]
```

## Technical Considerations

### GitHub API Integration
- **Authentication** - GitHub Personal Access Tokens, respecting standard environment variables
- **Rate Limiting** - Intelligent request throttling and retry strategies
- **Conditional Requests** - ETags and conditional requests to minimize API usage
- **Error Handling** - Graceful degradation with cached data when API is unavailable

### Caching Strategy
- **API Response Cache** - Store GitHub API responses with timestamps
- **Computed Data Cache** - Pre-computed dependency relationships and analysis
- **Cache Invalidation** - Configurable TTL, manual refresh, and smart invalidation triggers
- **Concurrent Access** - Safe for multiple prctl invocations and external tool access

### Dependency Tree Computation
This is a key differentiator - analyzing PR branch relationships to understand:
- Which PRs depend on others (child branches based on parent branches)
- Full dependency chains for complex stacked PR workflows
- Navigation helpers (find parent/child PRs for given PR)

### Output Flexibility
Multiple output formats to support different consumers:
- **Human-readable** - Formatted tables and trees for terminal use
- **JSON** - Structured data for scripts and integrations
- **Template-based** - Customizable formats using template engines

## Error Handling & Resilience

### Network Resilience
- Offline operation with cached data
- Clear indicators for data freshness and staleness
- Graceful fallbacks when GitHub API is unavailable
- User-friendly error messages with actionable suggestions

### Configuration Validation
- Repository access verification
- Authentication token validation
- Clear error messages for common configuration issues

## Future Integration Notes

While `prctl` is designed as a standalone CLI tool, it's architected to support:

- **`prui`** - A TUI application that will orchestrate prctl commands for interactive PR management
- **Editor Plugins** - Neovim integration calling prctl for PR operations within the editor
- **Shell Integrations** - Enhanced terminal workflows using prctl as the data backend

The modular design ensures `prctl` remains focused and testable while serving as a reliable foundation for these higher-level tools.

## Development Approach

### Phase 1: Core Foundation
- GitHub API client with authentication
- Basic PR listing and detail commands
- Simple file-based caching system
- Essential error handling

### Phase 2: Advanced Features
- Label and comment operations
- Dependency tree computation
- Branch management operations
- Cache optimization and invalidation strategies

### Phase 3: Polish & Integration
- Output formatting and templating
- Configuration management
- Documentation and testing
- Preparation for external tool integration

## Success Metrics

- **Functionality** - Replaces existing bash scripts with better performance and caching
- **Reliability** - Handles network issues gracefully, maintains data consistency
- **Performance** - Fast command execution through effective caching
- **Usability** - Clear command structure, helpful error messages, good documentation
- **Extensibility** - Clean foundation for TUI and editor integration development
