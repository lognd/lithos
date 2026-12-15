# G20502 `elab_arg_missing`, parameter `stages`

Status: current

Case of `G20502 elab_arg_missing` (lithos 11.11 directory rule 3, qualifier `stages`), decision GA-64 (D35, ticket ~ZDBBA96): a crossing primitive written with neither `stages:` nor `mtbf:` is `G20502 elab_arg_missing` naming `stages`; the fix-it suggests no number (6.7: no default). The first runnable case of the code (the unqualified A100 case has no complete source). The primary span is the primitive call. Nothing was run: no galena compiler exists yet.
