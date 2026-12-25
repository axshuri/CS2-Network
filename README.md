[🇬🇧 English](README.md) | [🇮🇷 فارسی](README.fa.md) | [🇷🇺 Русский](README.ru.md)

<p align="center">
  <img src="assets/readme/project-logo.svg" width="960" alt="CS2 Network Intelligence">
</p>
<h1 align="center">CS2 Network Intelligence</h1>

<p align="center"><strong>Trace the route. Compare the answers.</strong></p>

<p align="center">
  <img src="assets/readme/project-facts.svg" width="372" alt="Windows x64 · Rust 2021 · SQLite">
</p>

A Windows desktop tool for CS2 players and network engineers. Find Steam relays, measure the path to each address and see whether changing DNS resolvers changes the destination.

**Source v0.1.0 · Windows build unverified.** The last local build stopped at the missing MSVC linker (`link.exe`). No test binary ran. No successful Actions run or published release has been verified. [Validation record](IMPLEMENTATION_STATUS.md)

[Overview](#overview) · [Features](#features) · [Installation](#install) · [First trace](#first-trace) · [Screenshots](#screenshots) · [Settings](#settings) · [Privacy](#privacy) · [Architecture](#architecture) · [Development](#development) · [CI/CD](#automation) · [Roadmap](#roadmap) · [Contributing](#contributing) · [FAQ](#faq) · [License](#license)

<a name="overview"></a>

## Which test answers your question?

**Which relay can I reach?** Steam Datagram Relay (SDR) carries game traffic through Valve’s relay network. A server picker lets you manage which endpoints to block. Here you can also inspect each responding hop and compare saved routes before changing any rules.

**Would another DNS resolver help?** The [Steam configuration](src/discovery.rs) supplies numeric relay IPs directly. A trace to one of those IPs bypasses DNS. For a hostname, DNS Lab compares the addresses returned in each round. Only measured paths can establish a route difference.

<a name="features"></a>

## Feature guide

The following tools are implemented in source. Runtime validation is still pending.

| Workspace | What you can investigate |
|---|---|
| **Dashboard** | Relay and region counts, last probe, DNS summary, recent path changes and last inspected rules. |
| **Server Explorer** | Refresh CS2 SDR data, search by IP or location, filter by continent or address family and inspect port ranges. SQLite retains snapshots and change counts. |
| **Route Analyzer** | ICMP trace and echo, optional reverse DNS, TCP connect to a confirmed service, per-hop round-trip time (RTT) and response rates. Expand rows for IP classification, approximate location, operator and ASN when available. |
| **DNS Lab** | Compare system, Google, Cloudflare, Quad9, OpenDNS and custom profiles. Inspect A and AAAA answers, TTLs where available, query duration, timeouts and consistency. |
| **Route Comparison** | Compare two saved tests by destination, protocol, responders at matching TTLs, mean RTT and unanswered probes. |
| **Firewall Manager** | Select endpoints, regions or countries. Save presets and preview, create, inspect, enable, disable or remove tracked rules. Review stale entries and restore owned rules. |
| **Activity Logs** | Follow operation stages, cancel supported jobs, pause the log view, filter events and export TXT or JSON. |
| **Test History** | Reopen or delete completed tests and export CSV, JSON, Markdown or HTML reports. |

**Partial · UDP hop limits.** The probe varies the hop limit on a disclosed relay port. It cannot identify intermediate routers from UDP socket errors or perform an SDR handshake.

**Experimental · IPv6 relay discovery.** The parser accepts `ipv6` and the diagnostic code includes IPv6 probes. The inspected Steam response exposed IPv4 only. Live IPv6 operation remains unverified.

<a name="install"></a>

## Installation

If this repository has a published **Release**, download **CS2NetworkIntelligence-Windows-x64.zip** and `SHA256SUMS.txt`. The archive includes the guides. The standalone `CS2NetworkIntelligence.exe` is the alternative. If there is no release, use a [workflow artifact](#automation) or [build from source](#development).

In PowerShell, compare the hash with the matching line in the manifest. Extract the ZIP and open the executable as a standard user.

```powershell
Get-FileHash .\CS2NetworkIntelligence-Windows-x64.zip -Algorithm SHA256
```

The target is 64-bit Windows 10/11. SQLite is bundled. No installer is included. Additional DLL requirements on a clean Windows installation have yet to be verified.

<a name="first-trace"></a>

## Your first trace

1. In **Settings → Network metadata**, choose a provider or **Disabled**. The default is **ipwho.is**.
2. Select **Dashboard → Refresh Steam SDR**. In **Server Explorer**, choose **Trace** beside a relay.
3. In **Route Analyzer**, select **ICMP trace**, set repeats and timeout, then choose **Run diagnostic**.
4. Repeat the test. In **Route Comparison**, select the two records as **A** and **B**. Look for changes at TTLs where both tests received replies.

**Reading the result.** A silent hop followed by a responding destination can indicate ICMP filtering or rate limiting. Intermediate nonresponse and unsuccessful destination probes are separate measurements. Neither establishes in-game ping or packet loss. [Operator guide](USER_GUIDE.md)

<a name="screenshots"></a>

## Screenshots

**Gallery pending a verified desktop run.** Capture the application window at 1600 × 900 in dark mode. Use real measurements, redact sensitive addresses and save PNGs under [assets/readme](assets/readme/). Use the same display width and caption each image with its view and the task shown.

<a name="settings"></a>

## Configuration

The application creates its data directory automatically. Preferences live in SQLite. There is no separate configuration file.

```text
%LOCALAPPDATA%\CS2NetworkIntelligence\network.sqlite3
```

| Control | Available settings |
|---|---|
| **Settings** | Dark or light theme, 1–10 repeats, 100–5,000 ms timeout, 1–64 hops and optional reverse DNS. Save probe defaults explicitly. |
| **DNS Lab** | System lookup combines address families without TTL. Explicit profiles use UDP/TCP on port 53, DoT on 853 or DoH on 443 at `/dns-query`. Encrypted profiles need a TLS hostname. |
| **Network metadata** | ipwho.is, ipapi.co or Disabled. Successful lookups have a 24-hour database cache. In-memory results can last until restart or a provider change. |
| **Activity retention** | Keep 100–10,000 events, default 1,000. The viewer holds 1,500 events. Debug entries stay in memory. Retention excludes diagnostic history and the firewall audit. |

<a name="privacy"></a>

## Privacy and firewall safety

- **Local records.** Snapshots, IPs, hostnames, timings, resolver answers, presets and rule records are stored locally in plaintext. Review exports before sharing. Deleting a test leaves exported files intact.
- **Network requests.** Refresh contacts Steam. Probes contact targets. DNS queries go to the selected resolvers without changing system settings. Reverse lookups use the OS resolver.
- **Optional enrichment.** By default, eligible public IPs from new probes or selected history entries can go to ipwho.is. FlagCDN receives country-code requests. Private, shared and reserved ranges are excluded. **Disabled** stops new enrichment requests. A pending request can still finish.

> [!WARNING]
> **Firewall rules affect every program.** Each rule blocks outbound UDP to one IP and port interval across all Windows firewall profiles. Review the preview, approve elevation and confirm again in the helper. Rule readback alone cannot prove reachability. Keep the database until **Emergency restore** has removed all verified app-owned rules.

<a name="architecture"></a>

## Architecture

The desktop owns the application state. It runs one foreground job on a worker thread and enriches public responders on a separate queue. The route measurement can finish while GeoIP is still running.

```mermaid
flowchart TD
    UI["Desktop UI"] <--> App["Application state"]
    App --> Job["Foreground worker"]
    App --> Geo["GeoIP and ASN"]
    Job --> SDR["SDR discovery"]
    Job --> DNS["DNS Lab"]
    Job --> Route["Route probes"]
    Job --> FW["Firewall helper"]
    Job --> Ops["Progress and cancellation"]
    Geo --> Ops
    Ops --> Log["Activity logger"]
    SDR --> DB[("SQLite")]
    Job --> DB
    FW --> DB
    Geo --> DB
    Log --> DB
```

| Specification | Implementation |
|---|---|
| Platform | Windows desktop · `x86_64-pc-windows-msvc` |
| Language and UI | Rust 2021 · eframe/egui 0.31 · egui_plot 0.31 |
| Concurrency | Rust threads and channels, blocking Reqwest clients. No application-managed Tokio runtime. |
| Networking | Windows IP Helper, Winsock, firewall COM interfaces, Hickory DNS |
| Storage | SQLite via rusqlite 0.32 · Serde JSON |
| License | No project license declared |

### Project structure

```text
./
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs · ui.rs · ui_theme.rs
│   ├── discovery.rs · route.rs · dns.rs · compare.rs
│   ├── ip_classifier.rs · geoip_service.rs · asn_lookup.rs
│   ├── progress_manager.rs · activity_logger.rs
│   ├── firewall.rs · store.rs · export.rs
│   └── dashboard_components.rs · route_analyzer_ui.rs
├── research/
└── .github/workflows/
```

The [entry point](src/main.rs) dispatches the desktop and elevated helper. [UI state](src/ui.rs) coordinates probes, progress and reports. [Storage](src/store.rs) separates measurements from rule inventory and audit records. [Architecture notes](TECHNICAL_ARCHITECTURE.md) · [Enhancement audit](research/ENHANCEMENT_AUDIT.md)

<a name="development"></a>

## Build from source

Use **Code → Download ZIP** or clone the URL shown under **Code**. Open the extracted directory containing [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock) in Developer PowerShell. Install stable Rust with Cargo, rustfmt and Clippy, Visual Studio C++ Build Tools with x64 MSVC, and a Windows SDK.

```powershell
rustup target add x86_64-pc-windows-msvc
cargo fmt --all -- --check
cargo check --locked --workspace
cargo clippy --locked --workspace --all-targets
cargo test --locked --workspace
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Expected executable after a successful build

```text
target\x86_64-pc-windows-msvc\release\CS2NetworkIntelligence.exe
```

If Cargo reports `link.exe` missing, check the MSVC C++ workload and reopen Developer PowerShell. [Build and release guide](BUILD.md)

<a name="automation"></a>

## GitHub Actions and releases

The [Windows build](.github/workflows/windows-build.yml) runs on pushes to any branch, pull requests targeting `main`, manual dispatch and workflow calls. Pushes and pull requests that touch only Markdown or `research/` are skipped.

The Windows runner checks formatting, runs Clippy, tests and Cargo checks, builds the release and starts the packaged EXE with `--startup-check`. This checks nine page bodies headlessly. Native window rendering needs a separate test.

After a successful run, open **Actions → Windows build → Artifacts** and download `CS2NetworkIntelligence-Windows-x64` within 21 days. Extract the inner ZIP or use the `portable` directory.

The [release workflow](.github/workflows/release.yml) validates stable tags such as `v0.1.0`, reuses the build, verifies checksums and publishes the ZIP, EXE, SHA-256 manifest and generated notes. Ordinary pushes do not publish releases.

<a name="roadmap"></a>

## Roadmap

- [x] Implement the desktop views, relay discovery, diagnostic engines and local storage in Rust.
- [x] Add activity logging, enrichment and Windows build workflows to the source tree.
- [ ] Complete Windows compilation, automated tests and native launch checks.
- [ ] Validate IPv6, live GeoIP and firewall recovery on an isolated Windows host.
- [ ] Verify downloadable artifacts and a tagged release, then publish genuine screenshots.

<a name="contributing"></a>

## Contributing

Fork the repository, create a branch such as `fix/trace-timeout` and run the [development checks](#development). Open a pull request describing the behavior change and test results. Include a focused regression test and keep all three READMEs in sync.

For bug reports, include the Windows version, commit or tag, probe mode, timeout, reproduction steps and expected versus observed results. Remove identifying addresses and credentials from logs.

<a name="faq"></a>

## FAQ

**Does it change CS2 or require administrator access?**<br>
The source contains no game-file edits or process injection. Discovery and diagnostics run as a standard user. The firewall helper requests elevation for confirmed changes.

**Why did DNS Lab skip tracing?**<br>
Automatic comparison requires a complete batch, different address sets between resolvers in the same round and at most eight unique addresses. Each distinct IP gets one trace. Faster DNS responses alone say nothing about gameplay latency.

**Does a flag locate the router?**<br>
A flag represents the provider’s country code. GeoIP is approximate. A private address cannot establish the owner or country of a router. A gateway label requires a match with the recorded Windows next hop.

**Can I force matchmaking into a region?**<br>
A preset saves endpoint selections. Even an enabled block rule cannot guarantee which relay or match server CS2 will use. [Known limitations](KNOWN_LIMITATIONS.md)

<a name="license"></a>

## License and acknowledgments

**No project license is declared.** Public access alone does not grant permission to redistribute this application. The referenced projects retain their own terms.

The [reference study](research/REPOSITORY_ANALYSIS.md) examined [CS2 Server Picker](https://github.com/FN-FAL113/cs2-server-picker) and [Server Picker X](https://github.com/FN-FAL113/server-picker-x), both with GPLv3 license files, and [cs2serverblocker](https://github.com/fpsheaven/cs2serverblocker), whose inspected revision had no root license file. The study records an independent implementation without copied upstream application code or artwork.

Dependency terms are separate. eframe and Reqwest offer MIT or Apache-2.0. rusqlite uses MIT. The default font package also lists OFL-1.1 and Ubuntu-font-1.0. Before distributing a build, review the resolved dependencies, bundled fonts and required license, copyright and notice files. This project is independent of Valve.
