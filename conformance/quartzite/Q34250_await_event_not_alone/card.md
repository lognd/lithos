Q34250 await_event_not_alone
`<e>` is an event, and it stands alone in an `await`: a condition is looked at, an event is taken; let who changes `<the rest>` signal `<e>` too, or write `poll_until(<condition>, every: <p>)`
fix: write the accepted form that stands on page 11 of quartzite 1.0

Status: current. Stub: the check is not built.
