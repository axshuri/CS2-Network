<div align="center">

<strong>English</strong> · <a href="README.ru.md">Русский</a> · <a href="README.fa.md">فارسی</a>

<img src="assets/readme/relay-map.svg" width="100%" alt="CS2 Network Intelligence">

<a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml"><img src="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml/badge.svg?branch=main" alt="Windows build"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-146b58" alt="MIT"></a>
<a href="BUILD.md"><img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-1565ad" alt="Windows 10 / 11 x64"></a>
<a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2021-b94b28?logo=rust&logoColor=white" alt="Rust 2021"></a>
<a href="src/store.rs"><img src="https://img.shields.io/badge/SQLite-local-116855?logo=sqlite&logoColor=white" alt="SQLite"></a>
<a href="assets/readme/project-logo.svg"><img src="https://img.shields.io/badge/SVG-logo-473994" alt="SVG logo"></a>

<a href="https://github.com/axshuri/CS2-Network/releases">Releases</a>　·　<a href="https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml">Windows builds</a>　·　<a href="USER_GUIDE.md">User guide</a>　·　<a href="https://github.com/axshuri/CS2-Network/issues">Issues</a>

</div>

# CS2 Network Intelligence

**Did your route change, or did one router just stop answering?** This Windows desktop app lets you pick a Steam Datagram Relay (SDR), trace the path to its IP and compare the result with an earlier run. You can also compare DNS answers for a hostname.

## Get the Windows app

1. Look for a Windows x64 ZIP and `SHA256SUMS.txt` under [Releases](https://github.com/axshuri/CS2-Network/releases). If there’s no published package, sign in to [GitHub Actions](https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml), open a successful **Windows build** and download **CS2NetworkIntelligence-Windows-x64-N** under **Artifacts**.
2. Extract the Actions download first. It contains the portable ZIP and its checksum file. Compare the ZIP’s hash from `Get-FileHash .\CS2NetworkIntelligence-Windows-x64.zip -Algorithm SHA256` with the matching entry in `SHA256SUMS.txt`. For a release, substitute the downloaded filename.
3. Extract the portable ZIP and run `CS2NetworkIntelligence.exe`. Start with standard Windows permissions.

Actions artifacts expire after 21 days. You can also [build from source](#build-from-source). A workflow badge reports the state of the main branch. Check the commit attached to your download for the features it includes.

## Choose a relay and run your first test

1. In **Dashboard**, select **Check relays**. In **VPN layout**, use the large round button. The layout changes the controls and leaves your network connection unchanged.
2. Open **Server Explorer**, search by country or region and select **Trace** beside a relay. This fills in the destination in **Route Analyzer**.
3. Choose **ICMP trace** and click **Run diagnostic**. Find the saved result in **Test History**.
4. Repeat the test against the same IP with the same settings. In **Route Comparison**, mark the earlier run **A** and the later one **B**.

> [!IMPORTANT]
> **Check relays** refreshes Steam’s directory and summarizes local measurements. It sends no new TCP or traceroute probes. **Untested** means there is no saved run for that IP.

### What the report includes

**One per country** picks the listing with the most saved runs in each selected country. Unknown locations are omitted. Use **Countries** to select all or clear the selection. **Reset** restores all known countries. **All listings** includes every directory entry.

The report shows TCP connection successes, mean successful connection time, ICMP trace completions and the hop count of the latest trace if it reached the destination. Results are grouped by IP across ports. Export a report from **Test History** as CSV, JSON, Markdown or HTML.

## Read a trace

<img src="assets/readme/trace.svg" width="100%" alt="Example trace. Hop 2 is silent and the destination replies in 31 ms.">

In this example, hop 2 stayed silent. Hop 3 and the destination still replied. The final **31 ms** is the round trip from your PC to the destination. Adding the hop times would count parts of the path several times. A single silent hop cannot establish gameplay packet loss.

| Question | Where to look |
| --- | --- |
| Did the path change? | **Route Comparison** shows responding addresses and timings for runs A and B. |
| Did a resolver return a different address? | In **DNS Lab**, enter a hostname and select **Benchmark DNS**. A direct IP skips DNS. |
| Is a specific TCP service reachable? | In **Route Analyzer**, use **TCP connect** only for a verified service and port. Its timing does not measure CS2 match latency. |
| Why did an operation stop? | Open **Activity Logs** for stage details and errors. |

## Data and Windows Firewall

History and preferences live in `%LOCALAPPDATA%\CS2NetworkIntelligence\network.sqlite3`. Times are UTC. Review IP addresses, hostnames and local network details before sharing an export. **Settings** lets you disable GeoIP. When enabled, the chosen provider receives public responder IPs. FlagCDN receives country codes for flags.

**Firewall Manager** lets you preview changes before requesting Windows elevation. Selecting relays alone leaves firewall rules unchanged. Inspect the rule inventory again after applying a change.

## Build from source

Use Windows x64, Git, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK.

```powershell
git clone https://github.com/axshuri/CS2-Network.git
cd CS2-Network
cargo test --locked --workspace --all-targets
cargo build --locked --release
.\target\release\CS2NetworkIntelligence.exe --startup-check
.\target\release\CS2NetworkIntelligence.exe
```

The startup check renders the interface headlessly. It does not validate live connectivity or firewall changes. See [build and packaging](BUILD.md), [architecture](TECHNICAL_ARCHITECTURE.md) and [known limitations](KNOWN_LIMITATIONS.md).

## Report a problem

Include the build commit, Windows version, layout, steps to reproduce and the expected and actual results. Remove personal network identifiers from logs and screenshots.

Independent project, unaffiliated with Valve. Original project materials use the [MIT License](LICENSE). See [third-party notices](THIRD-PARTY-NOTICES.txt) for dependencies and fonts. See the [reference study and credits](research/REPOSITORY_ANALYSIS.md).
