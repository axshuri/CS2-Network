# Enhancement baseline

The existing workspace is a Rust 2021 binary with eframe/egui 0.31, egui_plot, Reqwest blocking, Hickory, bundled SQLite and windows 0.58. There is no git remote. The original source archive is retained. The previous status explicitly identifies the baseline as unverified. During the initial inspection Cargo fetched dependencies into target and generated Cargo.lock. Module declarations were staged before the expanded audit request.

## Application boundaries

* main.rs initializes per-user data, creates the eframe window and dispatches the privileged firewall helper. ui.rs owns one Connection, a pending mpsc receiver, history, UI selections, presets and a numeric page index. One job at a time avoids concurrent mutation. Silent waits include initial history reads, report export, UAC, geolocation (previously absent) and history reload after each job.
* discovery.rs fetches and parses actual Steam SDR JSON. store.rs retains snapshots, endpoints, history JSON, preferences, rules and audit. Replace only the endpoint cache in the existing transaction. Add isolated activity and GeoIP tables. New route fields must deserialize older history.
* route.rs uses synchronous Windows GetBestRoute2 and ICMP calls, transport sockets and optional PTR. It records per-TTL repeats and stops on a destination response. Current display groups all responders and unavailable RTTs together. Preserve per-sample evidence, store gateway separately and avoid treating intermediate silence as end-to-end loss.
* dns.rs performs OS, UDP, TCP, DoT and DoH resolution, checks replies, compares answer sets per round and optionally runs deduplicated route jobs via ui.rs. compare.rs compares matched TTLs. export.rs serializes JSON, CSV, HTML and Markdown.
* firewall.rs uses COM, a separately elevated child, an inventory and a durable audit trail. The existing dispatch returns before completion. Preserve both confirmations, readback and ownership validation, add helper status relay and never cancel in the middle of a change.
* Existing windows-build.yml runs formatting, lint, test, check, MSVC packaging, checksums and artifact upload. release.yml reuses it on validated stable tags. Keep triggers and artifact names. The local machine lacks Visual Studio and Windows SDK and the owner declined installation.

## Planned changes and risks

Extend ui, main, store, route, dns, firewall, Cargo and Windows packaging. Introduce progress_manager, activity_logger, ip_classifier, geoip_service, asn_lookup, route_analyzer_ui, dashboard_components and ui_theme. Use bounded background queues, explicit public-only lookup policy, ISO validation, separate activity retention and existing SQLite storage. Leave game files and system settings alone. Risks include old history JSON, concurrent SQLite writers, provider outages, flag font coverage, privileged-process lifecycle, UI sizing and untested native linking. No firewall changes are authorized by the enhancement task.
