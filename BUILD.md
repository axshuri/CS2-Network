# Build and distribution

Target Windows 10/11 x64. No build was performed in the source-writing session.

## GitHub Actions

1. Place Cargo.toml, src, .github/workflows, README.txt and the Markdown guides at the repository root. Include .gitignore and research notes. Keep the cloned repositories out of Git.
2. Enable Actions. Push a source change to any branch, open a pull request against main, or select Actions → Windows build → Run workflow on the default branch. Markdown-only and research-only push/PR changes are ignored.
3. Review each job log. A Windows runner configures stable MSVC, restores caches, checks formatting, runs Clippy, tests and check, then builds release and packages. Clippy warnings are visible. Compilation and test errors fail the run.
4. On success download CS2NetworkIntelligence-Windows-x64 from the run summary within 21 days. Extract the artifact and find the ZIP, SHA256SUMS.txt and portable directory. The portable manifest covers its files. The outer manifest covers the ZIP and EXE. Verify with Get-FileHash -Algorithm SHA256. Commit the generated Cargo.lock after review to pin future builds.
5. Manually run the acceptance checks below before tagging. For version 0.1.0, match the Cargo package version and use these commands from a tested commit.

~~~powershell
git tag -a v0.1.0 -m "Windows release 0.1.0"
git push origin v0.1.0
~~~

The tag workflow accepts stable vMAJOR.MINOR.PATCH tags, calls the same build and uses the GitHub-provided token only for publication with contents write permission. Check repository Actions permission settings and tag protections. No ordinary commit publishes a release. After publication use the repository Releases page or /releases/latest. No repository URL is configured here.

## Optional local build

Use Visual Studio C++ Build Tools, MSVC x64 and a Windows SDK, plus stable Rust and Cargo. From a developer PowerShell in this directory run

~~~powershell
rustup target add x86_64-pc-windows-msvc
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo check --workspace
cargo build --release --target x86_64-pc-windows-msvc
~~~

Expected output is target/x86_64-pc-windows-msvc/release/CS2NetworkIntelligence.exe. SQLite compiles from bundled C sources. TLS uses the Windows system trust store. Check DLL dependencies with dumpbin /dependents and launch on clean Windows 10 and 11 hosts before declaring the package portable. No installer is supplied.

## Acceptance checks still required

* Start as a standard user with a new data directory. Refresh twice and relaunch offline. Check revision, counts and raw snapshot retention. Exercise IPv4 and IPv6 when available.
* Compare ICMP to a known responding host and a route with missing replies. Check gateway, hover data, timing, reverse lookups and a known TCP service. Exercise UDP and verify absence of invented hops.
* Compare DNS over each supported transport. Test identical, differing and partial responses, disabled profiles and malformed input. Verify history after restart and inspect all export formats.
* In an isolated test VM with explicit permission, record baseline policy. Preview a single endpoint, cancel once and verify no mutation. Approve once, inspect scope and readback, disable, enable, simulate stale data and restore. Verify unrelated rules remain unchanged. Separately test connectivity with an appropriate UDP service. A silent probe alone proves nothing.
* Validate artifact contents and hash files, then validate the version workflow in a repository intended for release.
