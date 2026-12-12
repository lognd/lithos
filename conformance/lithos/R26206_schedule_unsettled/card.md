R26206 schedule_unsettled
the scheduling rounds of `lithos check`, of a `derive` pass or of a `rebind` reached their bound (carry ids plus one) with carries still changing: a feedback the `computed_from` fields do not declare (lithos 10.1, Scheduling)
fix: add the `computed_from` entry so the cycle is reported, or break the feedback with an `intent`
