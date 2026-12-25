# CS2 Network Intelligence

Independent Windows x64 desktop source for examining Steam Datagram Relay endpoints, DNS answers and measured routes. Rust, eframe, SQLite and Windows networking APIs. No game integration, background server or global DNS edits.

**Source review only.** This checkout has not passed a Windows build, unit tests or a launch test. The owner will run GitHub Actions. No binary or public release is included. Review [known limitations](KNOWN_LIMITATIONS.md) before testing.

## First build

Upload the contents of this project including the hidden .github directory to your own GitHub repository. Exclude research/repositories, target and dist. Push to main or a development branch. Under Actions → Windows build, open the run, review logs and download CS2NetworkIntelligence-Windows-x64 from Artifacts after a successful run. Extract the inner ZIP or use the portable directory. The generated Cargo.lock is included for review and should be committed after the first validated build.

Start CS2NetworkIntelligence.exe normally. Choose Refresh Steam SDR. Firewall writes require a separate preview and confirmation. No test or workflow requests elevation.

* [Build and tag instructions](BUILD.md)
* [User guide](USER_GUIDE.md)
* [Architecture](TECHNICAL_ARCHITECTURE.md)
* [Reference analysis](research/REPOSITORY_ANALYSIS.md)
* [Technical specification](research/TECHNICAL_SPECIFICATION.md)
* [Implementation plan](research/IMPLEMENTATION_PLAN.md)

## Data and attribution

Discovery reads [Steam SDR configuration](https://api.steampowered.com/ISteamApps/GetSDRConfig/v1/?appid=730). DNS profiles use [Google](https://developers.google.com/speed/public-dns/docs/using), [Cloudflare](https://developers.cloudflare.com/1.1.1.1/ip-addresses/), [Quad9](https://docs.quad9.net/) and [OpenDNS](https://meraki.cisco.com/lib/pdf/opendns_with_meraki_solution_guide.pdf). Confirm supported encrypted transports with each provider.

The local reference clones retain their own licenses and histories. This project contains independent implementation code. No upstream application code or artwork is included. Before public redistribution, review the resolved dependency licenses and supply their required notices. No project license has been selected by the owner.
