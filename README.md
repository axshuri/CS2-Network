[🇬🇧 English](README.md) | [🇮🇷 فارسی](README.fa.md) | [🇷🇺 Русский](README.ru.md)

<div align="center">

<img src="assets/readme/project-logo.svg" alt="CS2 Network Intelligence" width="960">

<h1>CS2 Network Intelligence</h1>

<p>
  <a href="Cargo.toml"><img src="assets/readme/project-facts.svg" width="372" alt="Windows x64 · Rust 2021 · SQLite"></a>
  <a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml"><img src="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml/badge.svg?branch=main" alt="Windows build · main"></a>
  <a href="https://github.com/axshuri/CS2-Network/releases"><img src="https://img.shields.io/github/v/release/axshuri/CS2-Network" alt="Latest stable release"></a>
</p>

<p><strong>Trace the route. Compare the answers.</strong></p>

<p>Find Steam relays, investigate a slow hop and check whether two DNS resolvers send you to the same address.</p>

</div>

> [!NOTE]
> **Project status · 2026-12-25** — [Windows build #3](https://github.com/axshuri/CS2-Network/actions/runs/51767229662) passed for [`198e3fa`](https://github.com/axshuri/CS2-Network/blob/198e3fae4c6bb40bcac6c9faba22f7b4ecdeaf3f/Cargo.toml). GitHub built the x64 executable, ran the tests and headless startup check, and uploaded a portable artifact. **0.1.0** is the Cargo package version. No tagged release was listed. Interactive use, live probes and firewall changes still need validation.

## Contents

- [Introduction](#overview) · [Download](#download) · [Features](#features) · [Screenshots](#screenshots) · [Installation](#install) · [First trace](#first-trace)
- [Server Explorer](#explorer) · [Route Analyzer](#analyzer) · [DNS Lab](#dns) · [Route Comparison](#comparison)
- [Firewall Manager](#firewall) · [Activity Logs](#activity) · [Test History](#history) · [Settings](#settings)
- [Architecture](#architecture) · [Privacy and security](#privacy) · [Limitations](#limitations) · [Build](#development)
- [Validation](#validation) · [CI/CD](#automation) · [Roadmap](#roadmap) · [Contributing](#contributing) · [FAQ](#faq) · [License and credits](#license)

---

<a name="overview"></a>

## Introduction

A CS2 player sees a higher ping after changing DNS. Did the resolver return a different address, did the route to the same address change, or did one router simply stop answering probes? CS2 Network Intelligence gives players and network engineers separate measurements for each question.

### How it works

1. **Discover.** Steam Datagram Relay (SDR) forwards game traffic through Valve’s network. The app reads [Steam’s CS2 configuration](https://api.steampowered.com/ISteamApps/GetSDRConfig/v1/?appid=730) and keeps each relay address paired with its port range.
2. **Measure.** Trace a numeric relay IP directly. For a hostname, compare DNS answers first and trace distinct destinations when appropriate.
3. **Compare.** Revisit the same destination over time. Inspect the responding addresses, round-trip times (RTT) and missing replies before deciding whether to change a firewall rule.

---

<a name="download"></a>

## Download

| Channel | Where to look | What to expect |
|---|---|---|
| **GitHub Actions** | [Windows build](https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml) | Choose a successful run and open **Artifacts → CS2NetworkIntelligence-Windows-x64-N**. Sign in to GitHub. Retention is 21 days. |
| **GitHub Releases** | [Releases](https://github.com/axshuri/CS2-Network/releases) | No release at review time. Once published, download `CS2-Network-vX.Y.Z-windows-x64.zip` and `SHA256SUMS.txt` together. |
| **Source** | [axshuri/CS2-Network](https://github.com/axshuri/CS2-Network) | If the artifact has expired, use a newer successful run or [build locally](#development). |

---

<a name="features"></a>

## Features and verification

**Implemented** describes code in the reviewed commit. The verification column names the evidence. A passing fixture test covers the specified behavior only. **Planned** checks appear in the [roadmap](#roadmap).

| Feature | Scope | Status | Verification |
|---|---|---|---|
| Desktop | Nine views, dark and light themes | Implemented | Headless startup passed. Native window unverified. |
| [SDR](src/discovery.rs) | Relay parsing and cached snapshots | Implemented | Parser and cache tests. Separate live API sample. |
| [ICMP / TCP](src/route.rs) | Trace, echo, connect | Implemented | Address conversion and sample logic tested. Live probes pending. |
| UDP | Hop-limit probes | Partial | Socket implementation only. No router attribution. |
| SDR IPv6 | Optional relay address field | Experimental | Synthetic input only. |
| [DNS Lab](src/dns.rs) | Resolver timing and address sets | Implemented | Wire parsing, TTL and comparison tests. Live providers pending. |
| [GeoIP / ASN](src/geoip_service.rs) | IP classification and network context | Implemented | Address ranges and mock cache tested. Live flags pending. |
| [Firewall](src/firewall.rs) | Scoped Windows rules | Implemented | Validation tests only. No verified policy change. |
| [History](src/store.rs) / [Export](src/export.rs) | SQLite and reports | Implemented | In-memory persistence and format tests. |
| [Activity](src/activity_logger.rs) | Progress, cancellation and retention | Implemented | Unit tests. Long interactive sessions unverified. |

---

<a name="screenshots"></a>

## Screenshots

**Capture plan · no verified screenshots yet.** Use the actual Windows application at **1600 × 900**, dark theme, consistent scaling. Hide sensitive addresses, hostnames and account details. Save PNGs in [assets/readme](assets/readme/) and caption them with the tested build and task.

<details>
<summary><strong>Planned gallery and filenames</strong></summary>

| View and filename | Capture |
|---|---|
| Dashboard · `dashboard.png` | Refresh time and recent tests |
| Server Explorer · `server-explorer.png` | Filtered relays and port intervals |
| Route Analyzer · `route-analyzer.png` | RTT plot and expanded hop |
| DNS Lab · `dns-lab.png` | Two resolvers on one hostname |
| Route Comparison · `route-comparison.png` | Matched TTLs in A and B |
| Firewall Manager · `firewall-manager.png` | Preview only, before confirmation |
| Activity Logs · `activity-logs.png` | Filtered operation details |
| Test History · `test-history.png` | Saved report and export actions |
| Settings · `settings.png` | Provider and retention controls |

</details>

---

<a name="install"></a>

## Installation and first setup

The build targets **Windows 10/11 x64** with bundled SQLite. The Windows runner is the verified environment. Clean-system DLL requirements and compatibility across Windows versions remain open. No installer is included.

1. Extract the downloaded Actions artifact. Find `CS2NetworkIntelligence-Windows-x64.zip` beside `SHA256SUMS.txt`. For a release, substitute the actual versioned ZIP name below.
2. Run the following in PowerShell from that directory. Compare the result with the ZIP entry in the manifest.

```powershell
Get-FileHash .\CS2NetworkIntelligence-Windows-x64.zip -Algorithm SHA256
```

3. If the hash matches, extract the portable ZIP and open `CS2NetworkIntelligence.exe` as a standard user.
4. Before measuring, review **Settings → Network metadata**. The default provider is **ipwho.is**. Choose **Disabled** to prevent external enrichment.

<a name="first-trace"></a>

### First network trace

1. Select **Dashboard → Refresh Steam SDR**. In **Server Explorer**, choose **Trace** beside a relay.
2. In **Route Analyzer**, select **ICMP trace**, set repeats and timeout, then choose **Run diagnostic**.
3. Repeat the test. In **Route Comparison**, select the two records as **A** and **B**. Look for changes at TTLs where both tests received replies.

> [!IMPORTANT]
> A trace measures responses to diagnostic probes. It does not measure CS2 gameplay latency or prove that game packets were lost. A router may limit ICMP replies while continuing to forward traffic.

---

<a name="explorer"></a>

## Server Explorer

**Refresh Steam SDR** downloads the configuration for app ID `730`. [Discovery](src/discovery.rs) reads the location codes in `pops`, descriptions and relay addresses. [SQLite](src/store.rs) stores the raw response, revision, retrieval time and endpoint changes. Failed parsing leaves the previous usable cache in place.

Search by IP, code, name or country. Filter by continent and address family. **Select visible** uses the filter. Clicking a country or location code selects the whole group, including hidden rows. **Locate** requests approximate public IP metadata independently of Steam’s label.

---

<a name="analyzer"></a>

## Route Analyzer

| Mode | What the probe measures | Interpretation |
|---|---|---|
| **ICMP trace** | Successive TTL or hop limits, with repeated probes at each step. | TTL expiry identifies a responder. A matching echo confirms the destination. |
| **ICMP echo** | Direct replies from the destination. | Checks ICMP responsiveness. The configured TTL is not a hop count. |
| **TCP connect** | Time to establish a connection to a service you confirm. | A relay UDP port gives no evidence of a TCP listener. |
| **UDP hop limits** | One byte per attempt to a port in the discovered relay range. | No SDR handshake or correlated ICMP error capture. A silent socket cannot identify routers. |

```mermaid
flowchart TD
    A["IP and probe mode"] --> B["Windows route and gateway"]
    B --> C["Collect repeated probes"]
    C --> D["Trace mode and another hop needed?"]
    D -->|1| E["Increase hop limit"]
    E --> C
    D -->|2| F["Save completed measurement"]
    C --> G["Classify observed addresses"]
    G --> H["Optional public GeoIP queue"]
```

**1** Continue only if the destination has not replied and the hop limit allows it. **2** Stop after a direct test, a destination reply or the final permitted hop. Enrichment runs independently.

<details>
<summary><strong>Reading the hop table and loss indicators</strong></summary>

The chart plots mean RTT by TTL. Rows separate individual responders and show minimum, average and maximum timed replies. **TTL** percentages count attempts without usable timing across that entire step, including errors. **Target** percentages count unsuccessful attempts at a step where the destination replied. An unavailable RTT has no numeric value.

Click an IP or hostname to copy it. Expand a hop for sample timestamps, status, organization, autonomous system number (ASN), prefix and coordinates when supplied. A local gateway label requires an exact match to the recorded Windows next hop. Private addresses give no reliable country or operator attribution.

</details>

---

<a name="dns"></a>

## DNS Lab

Explicit profiles query **A** and **AAAA** separately. Record TTL is a cache lifetime in seconds. It has a different meaning from the hop limit in a trace. Query duration includes connection setup when applicable.

Enter a **hostname**. Enable System, Google, Cloudflare, Quad9, OpenDNS or a custom profile. Use **Benchmark DNS** to compare query times, returned addresses, record lifetimes, timeouts and consistency. **Benchmark and trace differing addresses** adds the following decision.

```mermaid
flowchart TD
    A["Query selected resolvers"] --> B["Group replies by resolver and round"]
    B --> C["Any error or no same-round difference"]
    B --> D["Different sets and at most eight unique IPs"]
    B --> E["Different sets and over eight unique IPs"]
    C --> F["Skip automatic traces"]
    E --> F
    D --> G["One ICMP trace per distinct IP"]
    F --> H["Save DNS results and available routes"]
    G --> H
```

A shared IP gets one observation, even if several resolvers returned it. If answers change together between rounds, the app records variation over time. That alone cannot attribute a route change to a resolver. Numeric SDR destinations bypass DNS selection entirely.

<a name="comparison"></a>

### Route Comparison

Select two saved measurements as **A** and **B**. [Comparison](src/compare.rs) matches TTLs, marks insufficient replies and reports changes in address sets, mean RTT and nonresponse in percentage points. For a useful baseline, keep the destination, mode, port and probe settings constant. A changed responder can also reflect load balancing.

---

<a name="firewall"></a>

## Firewall Manager

> [!WARNING]
> **Firewall rules affect every program.** Each rule blocks outbound UDP to one IP and port interval across all Windows firewall profiles. Review the preview, approve elevation and confirm again in the helper. Rule readback alone cannot prove reachability. Keep the database until **Emergency restore** has removed all verified app-owned rules.

Save a selection as a preset or choose **Preview block selection**. Loading a preset selects exact endpoints without applying policy. Review the IPs and port ranges before choosing **Confirm and request elevation**. Use the same Windows account for the helper.

```mermaid
flowchart TD
    A["Preview the plan"] --> B["Confirm and approve UAC"]
    A --> C["Cancel or deny"]
    B --> D["Helper checks current data and ownership"]
    C --> F["Stop before changes"]
    D --> E["Invalid plan or declined confirmation"]
    E --> F
    D --> G["Confirm in helper"]
    G --> H["Apply each rule via COM"]
    H --> I["Check readback and record outcome"]
    I --> J["Inspect inventory and recover if needed"]
```

<details>
<summary><strong>Inspection, partial failures and recovery</strong></summary>

**Inspect Windows rules** checks tracked IDs against Windows. Enable, disable or remove an individual rule, or preview unblocking a selection. An endpoint absent from the current snapshot is marked stale. A scope or ownership mismatch stops changes to that rule.

A batch can succeed in part. After a failure or a helper timeout, inspect the inventory and the separate firewall audit before retrying. **Emergency restore** previews removal of all tracked rules. It cannot reconstruct a lost database, undo unrelated policies or guarantee a particular matchmaking region.

</details>

---

<a name="activity"></a>

## Activity Logs

Expand **+ Activity** to see stages and elapsed time. A percentage counts known work units. A spinner means the total is unknown. Cancellation takes effect at a safe boundary, sometimes after a network timeout. Once a database commit or firewall change starts, the panel cannot cancel it.

Pause scrolling without stopping the worker. Search by text, filter by severity or module, expand an event for its operation ID and copy selected rows. TXT and JSON export use the filtered memory window. **Clear visible** hides entries for the session.

<a name="history"></a>

### Test History and export

Open a completed report and choose **CSV** for individual samples, **JSON** for the structured report, or **Markdown** or **HTML** for a summary with details. Exports are saved beside the database. Live enrichment is separate from the recorded measurements. Deletion requires confirmation and leaves previously exported files intact.

---

<a name="settings"></a>

## Configuration and settings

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

---

<a name="architecture"></a>

## Architecture

[Application state](src/ui.rs) owns a single foreground job. Workers report progress through [operation handles](src/progress_manager.rs) and return results through channels. Observed IPs can enter a second worker queue while probes continue. The elevated firewall helper runs as a separate process.

```mermaid
flowchart TD
    A["eframe desktop"] <--> B["Application state"]
    B --> C["Foreground worker"]
    B --> G["GeoIP and ASN queue"]
    C --> D["Steam SDR"]
    C --> E["DNS and route diagnostics"]
    C --> F["Windows Firewall helper"]
    C --> H["Operation progress"]
    G --> H
    H --> I["Activity logger"]
    C --> J["SQLite"]
    G --> J
    F --> J
    I --> J
```

<a name="stack"></a>

### Technology stack

| Specification | Implementation |
|---|---|
| Platform | Windows desktop · `x86_64-pc-windows-msvc` |
| Language and UI | Rust 2021 · eframe/egui 0.31 · egui_plot 0.31 |
| Concurrency | Rust threads and channels, blocking Reqwest clients. No application-managed Tokio runtime. |
| Networking | Windows IP Helper, Winsock, firewall COM interfaces, Hickory DNS |
| Storage | SQLite via rusqlite 0.32 · Serde JSON |
| License | No project license declared |

<details>
<summary><strong>Project structure and module guide</strong></summary>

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

</details>

---

<a name="privacy"></a>

## Privacy and security

- **Local records.** Snapshots, IPs, hostnames, timings, resolver answers, presets and rule records are stored locally in plaintext. Review exports before sharing. Deleting a test leaves exported files intact.
- **Network requests.** Refresh contacts Steam. Probes contact targets. DNS queries go to the selected resolvers without changing system settings. Reverse lookups use the OS resolver.
- **Optional enrichment.** By default, eligible public IPs from new probes or selected history entries can go to ipwho.is. FlagCDN receives country-code requests. Private, shared and reserved ranges are excluded. **Disabled** stops new enrichment requests. A pending request can still finish.

**Before sharing a report**, check for public IPs, internal hostnames and resolver details. The optional RDAP link opens a public registry lookup in your browser. GeoIP and country flags describe provider data. They cannot establish the physical location of a router.

---

<a name="limitations"></a>

## Known limitations

- **Experimental.** The relay parser accepts `ipv6`. The [sampled Steam response](research/REPOSITORY_ANALYSIS.md) contained IPv4 relay addresses only. Live IPv6 route and firewall behavior remains unverified.
- **Partial.** UDP probing cannot reconstruct a complete router path. Timeouts, local errors and filtered replies can all leave gaps.
- **Not implemented.** Continuous MTR sweeps, a game-protocol handshake, automatic matchmaking control and an installer.
- **Operational limits.** History is loaded in memory. Activity persistence is best effort. Provider failures and stale cache entries can leave metadata unavailable or outdated. [Full limitations](KNOWN_LIMITATIONS.md)

---

<a name="development"></a>

## Build from source

Use Developer PowerShell on Windows with Git, stable Rust via rustup, Cargo, rustfmt, Clippy, Visual Studio C++ Build Tools, MSVC x64 and a Windows SDK. Keep [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock) together. The bundled SQLite build needs the C toolchain.

```powershell
git clone https://github.com/axshuri/CS2-Network.git
cd CS2-Network
rustup target add x86_64-pc-windows-msvc
$env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS = '-C target-feature=+crt-static'
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo check --locked --workspace --all-targets
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Run the resulting binary from the repository root. If Cargo cannot find `link.exe`, check the MSVC C++ workload and reopen Developer PowerShell. [Build guide](BUILD.md)

```powershell
.\target\x86_64-pc-windows-msvc\release\CS2NetworkIntelligence.exe
```

---

<a name="validation"></a>

## Testing and validation

The [local implementation record](IMPLEMENTATION_STATUS.md) describes an earlier attempt blocked by the missing linker. The later [GitHub run](https://github.com/axshuri/CS2-Network/actions/runs/51767229662) used a Windows runner with MSVC. These results refer to different environments.

| Evidence | Result for `198e3fa` |
|---|---|
| Formatting · Clippy · Cargo check | Passed on GitHub Actions. |
| Unit tests | CI step passed. Source contains 16 tests, including synthetic routes and mock DNS and GeoIP responses. |
| Release build · `--startup-check` · upload | Passed. The packaged EXE initializes local data and draws nine page bodies without opening a native window. |
| Interactive and live tests | Unverified. The four headless route-view sizes test for render output, not layout quality or responsiveness. |

<a name="automation"></a>

### Automated builds and releases

The [Windows workflow](.github/workflows/windows-build.yml) runs on pushes to `main`, pull requests into `main`, manual dispatch and release calls. It caches Cargo dependencies and checks, builds and tests the Windows x64 MSVC release package. The artifact name ends with the run attempt number.

The [release workflow](.github/workflows/release.yml) accepts `vX.Y.Z` or a numbered prerelease such as `v1.0.0-rc.1` (`alpha`, `beta`, `rc`). It checks the tagged build, uploads the ZIP, EXE, `BUILD-INFO.json` and `SHA256SUMS.txt` to a draft and verifies all four before publishing. **Run #3 predates these changes.** The updated workflows still need a hosted run. [CI/CD diagram and validation](research/CI_CD_REPORT.md).

---

<a name="roadmap"></a>

## Roadmap

- [x] Implement the Rust desktop, diagnostics, history and firewall controls.
- [x] Build the Windows x64 executable and pass the headless CI check.
- [x] Upload a portable Actions artifact.
- [ ] Verify native interaction, clean Windows installations and live IPv4/IPv6 measurements.
- [ ] Test rollback and policy enforcement separately in an isolated Windows VM.
- [ ] Capture the gallery and validate a tagged release.

---

<a name="contributing"></a>

## Contributing

Fork the repository, create a branch such as `fix/trace-timeout` and run the [development checks](#development). Open a pull request describing the behavior change and test results. Include a focused regression test and keep all three READMEs in sync.

[GitHub Issues](https://github.com/axshuri/CS2-Network/issues) · For bug reports, include the Windows version, commit or tag, probe mode, timeout, reproduction steps and expected versus observed results. Remove identifying addresses and credentials from logs.

---

<a name="faq"></a>

## FAQ

<details>
<summary><strong>Does the app change CS2 or require administrator access?</strong></summary>

The source contains no game-file edits or process injection. Discovery and diagnostics run as a standard user. The firewall helper requests elevation for confirmed changes.

</details>

<details>
<summary><strong>Can I force a matchmaking region?</strong></summary>

A preset saves endpoint selections. Even an enabled block rule cannot guarantee which relay or match server CS2 will use. [Known limitations](KNOWN_LIMITATIONS.md)

</details>

<details>
<summary><strong>Does faster DNS reduce my game ping?</strong></summary>

A faster query can shorten name resolution. The app cannot infer a gameplay improvement from that timing. For a fixed relay IP there is no forward lookup to optimize. [User guide](USER_GUIDE.md)

</details>

---

<a name="license"></a>

## License and acknowledgments

**No project license is declared.** Public access alone does not grant permission to redistribute this application. The referenced projects retain their own terms.

Dependency terms are separate. eframe and Reqwest offer MIT or Apache-2.0. rusqlite uses MIT. The default font package also lists OFL-1.1 and Ubuntu-font-1.0. Before distributing a build, review the resolved dependencies, bundled fonts and required license, copyright and notice files. This project is independent of Valve.

### Acknowledgments

The [reference study](research/REPOSITORY_ANALYSIS.md) examined [CS2 Server Picker](https://github.com/FN-FAL113/cs2-server-picker) and [Server Picker X](https://github.com/FN-FAL113/server-picker-x), both with GPLv3 license files, and [cs2serverblocker](https://github.com/fpsheaven/cs2serverblocker), whose inspected revision had no root license file. The study records an independent implementation without copied upstream application code or artwork.

The documentation layout draws on [Nanaininai](https://github.com/axshuri/Nanaininai). Technical claims refer to CS2 Network’s own source and build records. [Documentation audit](research/DOCUMENTATION_AUDIT.md)
