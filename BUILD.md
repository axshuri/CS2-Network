# Build and distribution

Target Windows 10/11 x64. The local release attempt stopped because the Windows MSVC linker was unavailable. See IMPLEMENTATION_STATUS.md.

## GitHub Actions

1. Place Cargo.toml, Cargo.lock, src, .github/workflows, README.txt, IMPLEMENTATION_STATUS.md and the Markdown guides at the repository root. Include .gitignore and research notes. Keep the cloned repositories out of Git.
2. Enable Actions. Push a source change to any branch, open a pull request against main, or select Actions → Windows build → Run workflow on the default branch. Markdown-only and research-only push/PR changes are ignored.
3. Review each job log. A Windows runner configures stable MSVC, restores caches, checks formatting, runs Clippy, tests and check, then builds release and packages. Clippy warnings are visible. Compilation and test errors fail the run.
4. On success download CS2NetworkIntelligence-Windows-x64 from the run summary within 21 days. Extract the artifact and find the ZIP, SHA256SUMS.txt and portable directory. The portable manifest covers its files. The outer manifest covers the ZIP and EXE. Verify with Get-FileHash -Algorithm SHA256. The committed Cargo.lock is required for locked CI builds.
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

## Enhancement validation

The workflow starts the actual packaged executable with --startup-check in an isolated LOCALAPPDATA directory. This exercises the startup data loader and constructs egui frames for all nine pages without opening a native window, making external requests or editing the firewall. The release workflow compares downloaded files against the build manifest before publication. A headless frame cannot verify graphics drivers, visual layout or interactive responsiveness.

Use cargo fmt --check and cargo clippy --all-targets as additional checks. Reproduce CI with cargo build --locked --release --target x86_64-pc-windows-msvc. Keep IMPLEMENTATION_STATUS.md at the repository root for the packaging step.

## Acceptance checks still required

* Start as a standard user with a new data directory. Refresh twice and relaunch offline. Check revision, counts and raw snapshot retention. Exercise IPv4 and IPv6 when available.
* Compare ICMP to a known responding host and a route with missing replies. Check gateway, hover data, timing, reverse lookups and a known TCP service. Exercise UDP and verify absence of invented hops.
* Compare DNS over each supported transport. Test identical, differing and partial responses, disabled profiles and malformed input. Verify history after restart and inspect all export formats.
* In an isolated test VM with explicit permission, record baseline policy. Preview a single endpoint, cancel once and verify no mutation. Approve once, inspect scope and readback, disable, enable, simulate stale data and restore. Verify unrelated rules remain unchanged. Separately test connectivity with an appropriate UDP service. A silent probe alone proves nothing.
* Validate artifact contents and hash files, then validate the version workflow in a repository intended for release.

* At 1280×720, 1366×768, 1600×900 and 1920×1080, open the bottom panel during a trace. Check horizontal scrolling, independent GeoIP progress and cancellation. Verify route labels, copy actions, flags, timeouts, disabled external enrichment and lookup cache reuse using a permitted public target.
* Check log filtering, pause, visible clearing, TXT and JSON export, retention across restarts and independence of the firewall audit. Check pre-upgrade reports load without a gateway.
