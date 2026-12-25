# Implementation order and validation

1. Inspect upstream code and live schema. Record evidence and limitations.
2. Normalize endpoints, retain raw revisions and cache transactionally.
3. Collect route samples and hop statistics. Validate TTL expiry, timeouts and destination semantics.
4. Benchmark DNS providers with wire parsing and explicit error rows.
5. Compare complete address sets and measured paths without attributing static IPs to DNS.
6. Connect storage, reports, history and dashboard.
7. Add picker presets and isolated, confirmed firewall changes.
8. Wire the desktop views and chart. Check responsiveness on Windows.
9. Review service boundaries, persistence and recovery.
10. Add deterministic tests and manual acceptance steps.
11. Run format, lint, test, check, release build and packaging on Windows Actions. The owner will run builds later. No local installation, release or live firewall modification during source delivery.
