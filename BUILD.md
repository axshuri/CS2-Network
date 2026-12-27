# Build and distribution

Target Windows 10/11 x64. The local release attempt stopped because the Windows MSVC linker was unavailable. See IMPLEMENTATION_STATUS.md.

## GitHub Actions

Keep both workflows and the three scripts under `.github/ci/` in the same commit as the source, Cargo.lock, README.txt, LICENSE, THIRD-PARTY-NOTICES.txt and guides. Enable GitHub Actions and GitHub-owned actions on hosted Windows runners. No PAT or external signing key is needed. See [settings and validation](research/CI_CD_REPORT.md).

1. Push to main, open a PR against main, or choose [Windows build](https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml) → Run workflow. Check the source SHA and every step.
2. Sign in and download **CS2NetworkIntelligence-Windows-x64-N** from Artifacts within 21 days. N is the attempt number. Extract once, compare `Get-FileHash .\CS2NetworkIntelligence-Windows-x64.zip -Algorithm SHA256` with SHA256SUMS.txt, then extract the portable ZIP. Its internal manifest covers the executable, metadata and user guides.
3. For an official release, use a fresh tag on the tested commit. The following example **publishes a public prerelease** on a public repository.

~~~powershell
git tag -a v0.1.0-rc.1 -m "Windows release candidate 1"
git push origin v0.1.0-rc.1
~~~

Use `v0.1.0` instead for a stable release. The tag defines the release version. Cargo's own version remains visible in BUILD-INFO.json. Check [Releases](https://github.com/axshuri/CS2-Network/releases) for all four assets and verify the versioned ZIP against its accompanying manifest. Ordinary builds never publish. Retry a failed publishing job with its original build artifact. Investigate conflicting drafts manually and never move a released tag.

## Optional local build

Use Visual Studio C++ Build Tools, MSVC x64 and a Windows SDK, plus stable Rust and Cargo. From a developer PowerShell in this directory run

~~~powershell
rustup target add x86_64-pc-windows-msvc
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo check --locked --workspace --all-targets
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --locked --release --target x86_64-pc-windows-msvc
~~~

Expected output is target/x86_64-pc-windows-msvc/release/CS2NetworkIntelligence.exe. SQLite compiles from bundled C sources. TLS uses the Windows system trust store. Check DLL dependencies with dumpbin /dependents and launch on clean Windows 10 and 11 hosts before declaring the package portable. No installer is supplied.

## Enhancement validation

The workflow starts the actual packaged executable with --startup-check in an isolated LOCALAPPDATA directory. This exercises the startup data loader and constructs egui frames for all nine pages without opening a native window, making external requests or editing the firewall. The release workflow compares downloaded files against the build manifest before publication. A headless frame cannot verify graphics drivers, visual layout or interactive responsiveness.

Use cargo fmt --check and cargo clippy --all-targets as additional checks. Reproduce CI with cargo build --locked --release --target x86_64-pc-windows-msvc. Run .github/ci/Test-Pipeline.ps1 from 64-bit PowerShell to exercise packaging and the offline release tests.

## Acceptance checks still required

* Start as a standard user with a new data directory. Refresh twice and relaunch offline. Check revision, counts and raw snapshot retention. Exercise IPv4 and IPv6 when available.
* Compare ICMP to a known responding host and a route with missing replies. Check gateway, hover data, timing, reverse lookups and a known TCP service. Exercise UDP and verify absence of invented hops.
* Compare DNS over each supported transport. Test identical, differing and partial responses, disabled profiles and malformed input. Verify history after restart and inspect all export formats.
* In an isolated test VM with explicit permission, record baseline policy. Preview a single endpoint, cancel once and verify no mutation. Approve once, inspect scope and readback, disable, enable, simulate stale data and restore. Verify unrelated rules remain unchanged. Separately test connectivity with an appropriate UDP service. A silent probe alone proves nothing.
* Validate artifact contents and hash files, then validate the version workflow in a repository intended for release.

* At 1280×720, 1366×768, 1600×900 and 1920×1080, open the bottom panel during a trace. Check horizontal scrolling, independent GeoIP progress and cancellation. Verify route labels, copy actions, flags, timeouts, disabled external enrichment and lookup cache reuse using a permitted public target.
* Check log filtering, pause, visible clearing, TXT and JSON export, retention across restarts and independence of the firewall audit. Check pre-upgrade reports load without a gateway.

## Publish from GitHub Actions

After merging the workflow files into main, open Actions, choose **Publish Windows release**, then **Run workflow**. Select main and enter an unused version such as `0.2.0`, `v0.2.0` or `0.2.0-rc.1`. Manual releases add the lowercase `v` if omitted. Both `0.2.0` and `v0.2.0` produce tag `v0.2.0` and archive `CS2-Network-v0.2.0-windows-x64.zip`. Tags pushed directly must include the prefix. Running this workflow authorizes publication. The version is chosen manually. Cargo package metadata stays unchanged.

The workflow builds and checks the selected commit, creates the tag if missing, then publishes the verified assets and generated notes. It refuses to move existing tags or overwrite published releases. If publishing fails after tagging, rerun the failed job on the original run. Repository rules must allow the workflow token to create the tag and release. Ordinary main pushes only build. Pushing a matching version tag still publishes automatically.
