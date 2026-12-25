# Operator guide

## Discovery and selection

Launch normally. On Dashboard choose Refresh Steam SDR. The first run needs HTTPS access to Steam. A failed refresh preserves the last usable snapshot. The displayed refresh time applies to every row in the current snapshot. Counts refer to distinct endpoint tuples, location codes and recognized country labels. Unknown countries are excluded from the country count.

In Server explorer search addresses, codes, descriptions or countries. Select a family and continent. Check an endpoint, select visible results, or click a region code or country for the entire group, including hidden rows. Clear selections before making a new group. The picker saves exact selections under named profiles. Saving under an existing name replaces that profile. A saved selection does not force matchmaking.

## Diagnostics

Click Trace beside a relay to populate Route analyzer. Adjust repeats, timeout in milliseconds and maximum TTL. The settings page saves probe defaults. Enabling reverse DNS may add delay and sends PTR lookups through the system resolver.

* ICMP trace increases TTL until the destination responds or the limit is reached. The chart plots only measured mean RTT values. Hover the plot for coordinates, addresses for names, and missing percentages for status details. A later hop can respond after earlier silence.
* ICMP echo measures the destination directly. The direct TTL is a probe setting, not a hop count. Windows reports ICMP times in whole milliseconds, including zero.
* UDP hop limits sends a one-byte datagram per attempt to a port from the selected SDR range. Socket errors and silence do not identify the router. CS2 servers may ignore these datagrams.
* TCP connect requires confirmation of a known service. Do not infer one from an SDR UDP range. Connect time includes setup and is unrelated to game latency.

Missing is the percentage without usable timing at that TTL. It can include local errors. Unsuccessful destination attempts are reported only at a TTL with a confirmed response. Neither measure establishes game packet loss. Use Route comparison to select A and B from saved routes. Read the protocol, observed addresses, mean RTT difference and nonresponse percentage-point change together.

## DNS lab

Enter a hostname you are authorized to test. Enable profiles and use unique names. For a custom profile specify an IP and transport. HTTPS and TLS also require the provider's certificate hostname. Save profiles to retain changes. Plain DNS uses port 53, DoT 853 and DoH 443 with /dns-query. System lookup returns the combined OS address set and no TTL. Other profiles request A and AAAA separately. TTL is in seconds.

Benchmark DNS measures query duration including connection setup where applicable. The optional comparison sends ICMP to differing destinations only if the answer sets differ within a complete round, every query succeeded, and there are at most eight unique addresses. No DNS settings change. A repeated address gets one shared route observation per job. Different answers can reflect time, caching or policy. No automatic provider ranking is made.

## Firewall safety and recovery

Server picker → Inspect Windows rules reads tracked rule IDs against Windows. Select endpoints in the explorer and preview blocking. Check all IPs and port ranges. The rule scope includes every application and all profiles for outbound UDP to that exact endpoint. Confirm only if intended. Windows may show UAC and the helper asks again. Use the same Windows account. Inspect again after completion. Read the audit log for failures. A verified rule does not establish that traffic was blocked.

For a tracked rule preview Enable, Disable or Remove. Preview unblock selection removes matching tracked rules. Emergency restore previews removal of all inventoried rules, including stale ones. Confirm and inspect again. If interrupted, inspect the inventory and use restore. A missing tracked entry can be cleared by removing it. An ownership mismatch is refused. Keep the database until all changes are restored. If it is lost, inspect Windows Defender Firewall with Advanced Security manually and verify exact identity and scope against a backup before removing any rule. Never reset global firewall policy.

## History and privacy

Open Test history, select a completed test and export JSON, CSV, HTML or Markdown. Delete requires confirmation. Data and reports are in %LOCALAPPDATA%\CS2NetworkIntelligence. Exports contain IPs, names and timing. Deleting a test leaves exported files, discovery snapshots, presets and firewall audit records intact. Wait for jobs to finish before closing the application.
