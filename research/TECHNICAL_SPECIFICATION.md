# Windows implementation contract

Target Rust x86_64-pc-windows-msvc. Use eframe with a bounded foreground job count and background blocking I/O, SQLite transactions for raw snapshots and normalized endpoints, and JSON for versioned observations. A single worker per active job avoids a second asynchronous runtime. Store UTC times and measure durations with monotonic clocks.

Preserve each code, address and interval. A description is a location label. Only exact recognized country labels qualify for country grouping. An absent interval disables firewall and UDP operations. Compare configuration membership by stable endpoint identity. Keep last good data if retrieval fails.

Use Windows ICMP APIs for TTL probes. Keep time-exceeded responses separate from successful destination replies. UDP socket results cannot identify intermediary addresses without correlated ICMP errors. Never substitute ICMP for UDP. Require explicit selection of a known TCP service. Measure resolver records independently, deduplicate destinations, compare actual response sets only when complete and avoid causal attribution.

Preview exact outbound UDP changes. Use Microsoft firewall COM, unique IDs, inventory, durable audit and readback. Escalate only the mutating request. No background policy changes. Scope restore to verified ownership. Treat reachability after a change as inconclusive without independent transport evidence.

Risks include unverified IPv6 wire format, policy overrides, ICMP filtering, stale route caches, resolver filtering and native ABI compatibility. Validate via Windows CI and disposable Windows test hosts before distribution.
