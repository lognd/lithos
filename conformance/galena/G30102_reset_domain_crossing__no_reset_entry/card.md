# G30102 `reset_domain_crossing`, alternative: a domain with no reset entry

Status: current

Case of `G30102 reset_domain_crossing` (lithos 11.11 directory rule 3, qualifier `no_reset_entry`), decision GA-63 (D34, ticket ~ZDBBA96): the `n = 0` end of the second alternative of the template (a domain has `<n>` `reset:` entries with `sync: <d>`; exactly one is required). A52 is the `n = 2` end. Judgement call: the template names no site, so the primary span is the domain's clock entry (`sys`), the one site a domain with no entry has. Nothing was run: no galena compiler exists yet.
