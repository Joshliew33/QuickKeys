# Contributing to QuickKeys / 贡献指南

Thank you for your interest in contributing to **QuickKeys**!

## Development Setup / 开发环境

QuickKeys targets Windows 10 / 11 x64 and uses Rust stable with native Win32 APIs (`windows-sys`):

- Rust stable (`rustup`)
- Windows 10 / 11 SDK (providing `rc.exe`)
- MSVC Build Tools

## Verification Before Submitting a PR / 提交前验证

Run all checks locally before opening a pull request:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## Guidelines / 提交约定

- Keep changes focused and preserve existing behavior and portable data compatibility (`Data/library.dat`).
- Never commit personal `Data/`, `*.qkeys`, `*.ui`, secrets, or credentials.
- Use clear, conventional commit messages (e.g. `feat:`, `fix:`, `docs:`, `chore:`).
- For security-related findings, see [SECURITY.md](SECURITY.md) instead of opening a public issue.
