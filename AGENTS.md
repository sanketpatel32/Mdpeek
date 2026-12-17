# MDpeek builds

Use GitHub Actions or an on-demand CircleCI Windows run for builds, Clippy, and the Rust test suite. Keep local checks lightweight, such as formatting, diff checks, and testing downloaded builds. Compile locally only when the user requests it.

CI produces a portable Windows build on pushes to main, pull requests, and manual runs. Use the release workflow for installers. Verify the run's commit matches the requested revision. Get authorization before pushing unpublished changes or creating release tags.
