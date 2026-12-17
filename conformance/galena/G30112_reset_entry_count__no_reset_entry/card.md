# G30112 `reset_entry_count`, `n = 0`: a domain with no reset entry

Status: current

Case of `G30112 reset_entry_count` (formerly a cause or note of `G30102 reset_domain_crossing`; split by decision GA-66), decision GA-63 (D34, ticket ~ZDBBA96): the `n = 0` end of the second alternative of the template (a domain has `<n>` `reset:` entries with `sync: <d>`; exactly one is required). A52 is the `n = 2` end. Judgement call: the template names no site, so the primary span is the domain's clock entry (`sys`), the one site a domain with no entry has. Nothing was run: no galena compiler exists yet.
