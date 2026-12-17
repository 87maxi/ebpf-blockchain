# Contributing to eBPF Blockchain

Thank you for your interest in contributing to eBPF Blockchain!

## Getting Started

1. **Fork** the repository
2. **Clone** your fork: `git clone https://github.com/your-username/ebpf-blockchain.git`
3. **Create a branch**: `git checkout -b feature/your-feature-name`
4. **Make changes** following the guidelines below
5. **Test** your changes
6. **Submit a pull request**

## Code Guidelines

### Rust Code Style

- Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `cargo fmt` for formatting
- Run `cargo clippy -- -D warnings` before committing
- Document all public APIs with doc comments

### Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Examples:**
```
feat(consensus): implement quorum 2/3 verification
fix(p2p): resolve peer connection timeout issue
docs(architecture): update system architecture diagram
refactor(crypto): optimize key generation performance
```

## Testing

### Running Tests

```bash
# Run all tests
cargo test --release

# Run specific test
cargo test --release test_name

# Run eBPF tests
cargo test --release --features ebpf-tests
```

### Test Requirements

- All new features must include tests
- Aim for >70% code coverage
- Include unit tests and integration tests
- Test edge cases and error handling

## Documentation

- Update README.md if relevant
- Add inline documentation for public APIs
- Update API documentation if endpoints change
- Add examples for complex features

## Pull Request Process

1. Ensure all tests pass
2. Update documentation as needed
3. Rebase on main branch
4. Request review from maintainers
5. Address review feedback
6. Merge after approval

## Code Review

All pull requests require at least one approval from maintainers before merging.

### Review Checklist

- [ ] Code follows style guidelines
- [ ] Tests added and passing
- [ ] Documentation updated
- [ ] No unnecessary changes
- [ ] Security implications considered
- [ ] Performance impact analyzed

## Reporting Issues

### Bug Reports

When reporting a bug, please include:

1. **Description** - What went wrong
2. **Steps to reproduce** - How to trigger the bug
3. **Expected behavior** - What should have happened
4. **Actual behavior** - What actually happened
5. **Environment** - OS, Rust version, etc.
6. **Logs** - Any relevant logs or error messages

### Feature Requests

When requesting a feature:

1. **Summary** - Brief description
2. **Motivation** - Why is this needed?
3. **Proposed solution** - How should it work?
4. **Alternatives** - Other solutions considered

## Security

If you discover a security vulnerability:

1. **DO NOT** create a public issue
2. **Email** security@example.com
3. **Include** details about the vulnerability
4. **Allow** time for a fix before disclosure

## Getting Help

- Check existing [issues](https://github.com/your-repo/issues)
- Read the [documentation](docs/)
- Ask in GitHub [discussions](https://github.com/your-repo/discussions)

---

Thank you for contributing to eBPF Blockchain!
