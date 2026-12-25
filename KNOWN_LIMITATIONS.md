# Known limitations and outstanding validation

## Delivery status

* Source only at the owner's request. No Cargo dependency resolution, compilation, Clippy, unit test execution, GUI launch, Windows integration run, installer, binary ZIP, Actions run or release has been verified. The first CI run must generate Cargo.lock. The Rust formatter is not a type checker.
* Static reference review covered selected source paths, manifests and test inventories. It did not exhaustively read every reference file or execute the three tools.
* A live HTTP query confirmed CS2 revision 1797464577 and the observed IPv4 format. Application discovery and offline recovery are untested. The ipv6 input field is defensive and has only synthetic coverage. No geographical database is bundled. Exact-label matching can miss many countries. Region means Steam pop code. Codes and descriptions can change.
* The native bindings, eframe rendering, clean Windows runtime dependencies and GitHub release permissions require validation. No project signing, installer, license bundle or code signing certificate is included.

## Measurements

* ICMP is a diagnostic proxy. Filtering, route asymmetry, NAT, multipath and router rate limiting can affect results. A missing reply is not proof of data loss. Missing percentages include errors. Hop variability compares responding addresses within a TTL. The trace repeats samples per TTL rather than performing continuous MTR sweeps.
* UDP mode varies hop limits but lacks correlated ICMP error packet capture. It cannot provide a full UDP router path. A one-byte payload does not implement the SDR handshake. No in-game latency inference is supported. TCP requires user verification of the service. There is no automatic TCP service detection.
* Long sequential runs have no cancellation or progress by hop. Reverse DNS follows OS timeouts. System lookups may finish after the UI timeout. Socket timeouts are per operation. TLS handshake errors can be reported as generic failures. DoH supports /dns-query only. Provider support for encrypted transports has not been tested. Combined OS results may reflect cache and address-family policy. A failed query suppresses automatic correlation across the batch. DNS comparisons are capped at eight distinct addresses.
* History is loaded in memory and raw snapshots are retained without automatic rotation. Exports and the local database contain sensitive network metadata in plaintext. Detailed HTML and Markdown include the raw structured report. Large histories can slow startup.

## Firewall

* No mutations or live inspection were performed. Use an isolated Windows test VM first. Verification reads the configured rule back through COM. The app does not independently verify effective policy, active profile enforcement or gameplay connectivity. Windows policy overrides and service state can affect outcomes.
* Rules affect all programs sending UDP to each selected address and port range. Only UUIDs tracked by the current user's local database can be restored. Do not remove the database while rules exist. Missing or altered metadata, another Windows account at elevation, duplicate external rule names, nonstandard address normalization or a concurrent policy edit can prevent reliable recovery. The journal is local and is not tamper-proof. No atomic rollback across the entire batch. Restore removes owned rules, without reconstructing prior toggle history.
* Review stale and shared endpoints before acting. Reinspect manually after each operation. No automatic reconciliation or live monitoring. The helper may show an impractically large confirmation for bulk changes, so use small groups.
