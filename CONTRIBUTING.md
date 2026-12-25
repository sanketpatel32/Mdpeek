# Contributing to mdpeek

Mdpeek is now a native Rust application built with GPUI. Keep changes small, focused, and easy to review.

## Development setup

For a Windows build without compiling locally, open [Actions → CI](https://github.com/sanketpatel32/Mdpeek/actions/workflows/ci.yml), choose **Run workflow** and select the branch. The manual run checks and builds Windows only. Download the portable executable under **Artifacts** in the completed run. Builds are kept for seven days. Pushes to main and pull requests also check Linux and macOS.

For an on-demand CircleCI build, open the MDpeek project, choose **Trigger Pipeline** and select the branch. The Windows job runs formatting, Clippy and tests, then uploads `mdpeek.exe` under **Artifacts**. The workflow skips automatic push and pull request events to avoid duplicating GitHub Actions builds.

For a signed installer, use the [release workflow](https://github.com/sanketpatel32/Mdpeek/actions/workflows/release.yml) triggered by a version tag. The steps below are for local development.

1. Install a current stable Rust toolchain with `rustfmt` and `clippy`.
2. The terminal uses native libghostty-vt. On Linux, install Zig 0.17.x on your PATH for the source build. Windows x64 MSVC and macOS use checksum-verified prebuilt static libraries. Cargo selects rust-lld on Windows x64. The first build needs network access to the Ghostty release files.
3. Install platform dependencies required by GPUI. On Debian/Ubuntu:

   ```bash
   sudo apt-get install libxkbcommon-x11-dev libwayland-dev libxkbcommon-dev
   ```

4. Run the app:

   ```bash
   cargo run -p mdpeek
   ```

## Project layout

```text
crates/mdpeek/      Native GPUI application
assets/             Product logos and reusable visual assets
.github/workflows/  CI and release packaging
```

## Common commands

| Task | Command |
| --- | --- |
| Run app | `cargo run -p mdpeek` |
| Format | `cargo fmt` |
| Check formatting | `cargo fmt --check` |
| Lint | `cargo clippy -p mdpeek -- -D warnings` |
| Test | `cargo test -p mdpeek` |
| Release build | `cargo build --release -p mdpeek` |

## Pull requests

- Use conventional commit messages (`feat:`, `fix:`, `refactor:`, `docs:`, `test:`).
- Keep one logical change per commit where practical.
- Run formatting, lint, tests, and a manual smoke test before opening a PR.
- Include screenshots or a recording for UI changes.
- Do not commit credentials, local machine state, or generated `target/` output.

## Design principles

See [PRODUCT.md](PRODUCT.md). The application should remain quiet, fast, content-first, and familiar. Prefer standard desktop behavior over invented interaction patterns.
