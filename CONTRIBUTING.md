# Contributing to VectorChat

Thank you for your interest in contributing to VectorChat! This document provides guidelines and instructions for contributing to the project.

## 🤝 How to Contribute

### Reporting Bugs

1. **Search existing issues** first to avoid duplicates
2. **Use the bug report template** when creating new issues
3. **Provide detailed information**:
   - Steps to reproduce the problem
   - Expected behavior vs. actual behavior
   - Your environment (OS, app version, etc.)
   - Screenshots or error messages if applicable

### Suggesting Features

1. **Check existing feature requests** first
2. **Use the feature request template**
3. **Describe the use case** clearly
4. **Explain why it would benefit** the project

### Submitting Pull Requests

1. **Fork the repository** and create your branch from `main`
2. **Make your changes** following our coding standards
3. **Test thoroughly** across different scenarios
4. **Update documentation** if needed
5. **Submit a clear PR description** explaining the changes

## 🛠️ Development Setup

### Prerequisites

- **Rust** (latest stable)
- **Node.js 18+**
- **Ollama** (for testing semantic search)

### Initial Setup

```bash
# Clone your fork
git clone https://github.com/yourusername/VectorChat.git
cd VectorChat

# Install dependencies
npm install

# Start development server
npm run tauri:dev

# Build CLI tools
cd chatgpt-importer && cargo build --release
cd ../chatgpt-vectorizer && cargo build --release
```

### Running Tests

```bash
# Run all tests (when available)
npm test

# Run specific test suites
npm run test:unit
npm run test:integration
```

## 📋 Coding Standards

### Rust Code

- Follow **Rust API Guidelines**
- Use **rustfmt** for formatting: `cargo fmt`
- Run **clippy** for linting: `cargo clippy -- -D warnings`
- Write **doc comments** for public APIs
- Include **error handling** with proper types

### TypeScript/Svelte Code

- Use **TypeScript strict mode**
- Follow **Svelte conventions** for components
- Use **descriptive variable names**
- Add **JSDoc comments** for complex functions
- **Format code** with Prettier (when configured)

### Git Commit Messages

Follow **Conventional Commits** specification:

```
feat: add semantic search capability
fix: resolve memory leak in search results
docs: update README with new installation steps
style: format code with rustfmt
refactor: improve database query performance
test: add integration tests for importer
chore: update dependencies to latest versions
```

## 🏗️ Project Structure

### Backend (Rust)

```
chatgpt-importer/
├── src/
│   └── main.rs              # CLI entry point
├── Cargo.toml               # Dependencies

chatgpt-vectorizer/
├── src/
│   └── main.rs              # CLI entry point
├── Cargo.toml               # Dependencies

src-tauri/
├── src/
│   ├── main.rs              # Tauri entry point
│   ├── commands/            # IPC handlers
│   │   ├── search.rs        # Search commands
│   │   ├── conversations.rs # Conversation CRUD
│   │   └── mod.rs           # Module exports
│   ├── db/                  # Database layer
│   │   ├── schema.rs        # SQL queries
│   │   ├── models.rs        # Data structures
│   │   ├── connection.rs    # DB connection
│   │   └── mod.rs           # Module exports
│   ├── importer/            # Import logic
│   │   ├── parser.rs        # JSON parsing
│   │   ├── tree_flattener.rs # Thread reconstruction
│   │   └── mod.rs           # Module exports
│   └── lib.rs               # Library exports
└── Cargo.toml               # Dependencies
```

### Frontend (SvelteKit)

```
src/
├── lib/
│   ├── components/          # Svelte components
│   │   ├── ConversationList.svelte
│   │   ├── ConversationDetail.svelte
│   │   ├── EnhancedSearchBar.svelte
│   │   ├── SearchResultsViewer.svelte
│   │   ├── SearchFilters.svelte
│   │   └── MessageThread.svelte
│   ├── services/            # API wrappers
│   │   └── tauri.ts         # Tauri IPC
│   ├── utils/               # Utilities
│   │   ├── markdown.ts      # Markdown rendering
│   │   └── date.ts          # Date formatting
│   └── types/               # TypeScript types
├── routes/                  # Pages
│   └── +page.svelte         # Main application
└── app.css                  # Global styles
```

## 🎯 Priority Areas for Contribution

### High Priority

- **Search algorithms**: Improve ranking, add filtering
- **UI/UX improvements**: Better accessibility, responsive design
- **Performance optimizations**: Database queries, rendering
- **Testing**: Unit tests, integration tests

### Medium Priority

- **Features**: Export conversations, statistics dashboard
- **Documentation**: API docs, tutorials, examples
- **Internationalization**: Multi-language support

### Low Priority

- **Mobile apps**: React Native, Flutter versions
- **Advanced features**: Collaboration, sharing, cloud sync

## 🧪 Testing Guidelines

### Unit Tests

- Test **individual functions** in isolation
- Use **mock data** for consistent results
- Cover **edge cases** and error conditions

### Integration Tests

- Test **complete workflows** (import → search → view)
- Use **real data samples** (small, anonymized)
- Test **error recovery** scenarios

### Manual Testing

- Test on **different platforms** (Windows, macOS, Linux)
- Test with **large datasets** (1000+ conversations)
- Test **incremental updates** (re-running importer)

## 📝 Pull Request Guidelines

### Before Submitting

1. **Update documentation** if you changed functionality
2. **Add tests** for new features or bug fixes
3. **Run linters** and fix any issues
4. **Test thoroughly** on multiple platforms if possible

### PR Description Template

```markdown
## Description
Brief description of the changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Performance improvement
- [ ] Documentation update
- [ ] Code refactor

## Testing
- [ ] Unit tests pass
- [ ] Integration tests pass
- [ ] Manual testing completed

## Checklist
- [ ] Code follows project style guidelines
- [ ] Self-review completed
- [ ] Comments added to complex code
- [ ] Documentation updated
- [ ] No new warnings generated
- [ ] Tests added/updated
- [ ] All tests passing
```

## 🚀 Release Process

Maintainers will follow this process for releases:

1. **Update version numbers** in `package.json` and `Cargo.toml`
2. **Update CHANGELOG.md** with new features and bug fixes
3. **Create git tag**: `git tag -a v1.x.x -m "Release v1.x.x"`
4. **Push tags**: `git push origin v1.x.x`
5. **GitHub release** with release notes
6. **Build releases** for all platforms

## 📜 Code of Conduct

Be respectful, inclusive, and professional:

- **Respect different viewpoints** and experiences
- **Gracefully accept constructive criticism**
- **Focus on what's best for the community**
- **Show empathy** towards other community members

## 🆘 Getting Help

- **GitHub Issues**: Bug reports and feature requests
- **GitHub Discussions**: Questions, ideas, and general discussion
- **Documentation**: Check existing docs first

## 📄 License

By contributing, you agree that your contributions will be licensed under the **MIT License**.

---

Thank you for contributing to VectorChat! 🙏
