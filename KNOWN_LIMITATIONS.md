# Known limitations and outstanding validation

## Delivery status

* GitHub Windows build #3 for 198e3fa passed the Rust checks, release build and headless startup test with the committed Cargo.lock. This predates the revised workflows. Hosted verification of those changes, an interactive Windows session, a clean-machine test and a tagged publication remain outstanding.
* Static reference review covered selected source paths, manifests and test inventories. It did not exhaustively read every reference file or execute the three tools.
* A live HTTP query confirmed CS2 revision 1797464577 and the observed IPv4 format. Application discovery and offline recovery are untested. The ipv6 input field is defensive and has only synthetic coverage. No geographical database is bundled. Exact-label matching can miss many countries. Region means Steam pop code. Codes and descriptions can change.
* The native bindings, eframe rendering, clean Windows runtime dependencies and GitHub release permissions require validation. No project signing, installer, license bundle or code signing certificate is included.

## Measurements

* ICMP is a diagnostic proxy. Filtering, route asymmetry, NAT, multipath and router rate limiting can affect results. A missing reply is not proof of data loss. Missing percentages include errors. Hop variability compares responding addresses within a TTL. The trace repeats samples per TTL rather than performing continuous MTR sweeps.
* UDP mode varies hop limits but lacks correlated ICMP error packet capture. It cannot provide a full UDP router path. A one-byte payload does not implement the SDR handshake. No in-game latency inference is supported. TCP requires user verification of the service. There is no automatic TCP service detection.
* Cancellation is cooperative and can wait for an in-flight call. Traces have no reliable overall duration. Reverse DNS follows OS timeouts. System lookups may finish after the UI timeout. Socket timeouts are per operation. TLS handshake errors can be reported as generic failures. DoH supports /dns-query only. Provider support for encrypted transports has not been tested. Combined OS results may reflect cache and address-family policy. A failed query suppresses automatic correlation across the batch. DNS comparisons are capped at eight distinct addresses.
* History is loaded in memory and raw snapshots are retained without automatic rotation. Exports and the local database contain sensitive network metadata in plaintext. Detailed HTML and Markdown include the raw structured report. Large histories can slow startup.

## Firewall

* No mutations or live inspection were performed. Use an isolated Windows test VM first. Verification reads the configured rule back through COM. The app does not independently verify effective policy, active profile enforcement or gameplay connectivity. Windows policy overrides and service state can affect outcomes.
* Rules affect all programs sending UDP to each selected address and port range. Only UUIDs tracked by the current user's local database can be restored. Do not remove the database while rules exist. Missing or altered metadata, another Windows account at elevation, duplicate external rule names, nonstandard address normalization or a concurrent policy edit can prevent reliable recovery. The journal is local and is not tamper-proof. No atomic rollback across the entire batch. Restore removes owned rules, without reconstructing prior toggle history.
* Review stale and shared endpoints before acting. Successful requests trigger reinspection. Reinspect manually after failures. There is no continuous policy monitoring. The helper may show an impractically large confirmation for bulk changes, so use small groups.

## Enhancement limitations

* Provider accounts, service terms and quotas vary. External availability, actual PNG rendering and registry fields have not been verified. Metadata is approximate and can be stale. Missing flags fall back to ISO text. Registry information depends on the response or an explicit RDAP browser lookup. No bulk WHOIS scraping occurs.
* Successful cached metadata has a 24-hour database expiry. In-memory results and failures may remain until a provider change or restart. The UI presents enrichment separately from saved measurement exports. Closing the window during an operation can interrupt it. Existing history is still loaded into memory, asynchronously.
* Activity persistence is best effort. A full writer queue or a database error can leave events only in memory. The UI reports persistence errors. Activity may include hosts, addresses and interface details. Inspect exports before sharing. The older firewall audit remains separate and unpruned.
* The helper status wait times out after 15 minutes. A different elevated Windows user may have a separate database. A timeout does not establish whether the changes were applied. Inspect before repeating an operation.
* No observed runtime performance or end-user visual acceptance data is available. The four resolution cases are authored as headless route view tests. Neither those tests nor the packaged smoke check ran locally.
