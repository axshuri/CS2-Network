# CS2 Network Intelligence

Independent Windows x64 desktop source for examining Steam Datagram Relay endpoints, DNS answers and measured routes. Rust, eframe, SQLite and Windows networking APIs. No game integration, background server or global DNS edits.

## Enhancement build

The desktop now has a shared activity panel, cancellable measurements, a searchable log, classified hops, approximate GeoIP and ASN metadata, and a nine-page workspace. See [implementation status](IMPLEMENTATION_STATUS.md) and [enhancement audit](research/ENHANCEMENT_AUDIT.md). The local MSVC linker was unavailable. No executable or successful CI result has been verified.

**Network privacy** — Public responding IPs from new measurements and explicitly opened history entries can be sent to ipwho.is by default. Change Settings → Network metadata to Disabled before using these features to keep enrichment local. The alternate provider is ipapi.co. FlagCDN receives country-code requests. No private, shared, documentation or other excluded special-use address is eligible for external enrichment. GeoIP describes network registrations approximately.

## First build

Upload the contents of this project including Cargo.lock and the hidden .github directory to your own GitHub repository. Exclude research/repositories, target and dist. Push to main or a development branch. Under Actions → Windows build, open the run, review logs and download CS2NetworkIntelligence-Windows-x64 from Artifacts after a successful run. Extract the inner ZIP or use the portable directory. The workflow uses the included Cargo.lock and runs the packaged application in headless startup-check mode.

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
