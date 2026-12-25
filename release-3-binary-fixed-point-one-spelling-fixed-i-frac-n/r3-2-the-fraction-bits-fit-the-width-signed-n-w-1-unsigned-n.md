+++
id = "01MANRGPYV8P72QWSN84QW1NFS"
title = "R3-2 the fraction bits fit the width: signed n <= W - 1, unsigned n <= W"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANY4BR1KPYK5MS8T34NXADV"
reporter = "logandapp"
created = "2026-12-25T04:49:29Z"
updated = "2026-12-25T07:09:08Z"
idempotency_key = "designer-r3-2"
labels = ["designer-r3", "standalone"]
scope = ["crates/quartzite/quartzite-front/**"]

[[links]]
kind = "blocked-by"
target = "01MANRGPQ6QDR7J8GNHAE5YV6T"

[[acceptance]]
text = "fixed<i16, frac: 16> is R10201 syntax_unexpected at the start of the type, raised where the type is formed; fixed<i16, frac: 15>, fixed<u16, frac: 16> and fixed<i32, frac: 31> pass"
bound = true

[[acceptance]]
text = "fixed<int<a..=b>, frac: n> keeps the check of today on n (0..=31)"
bound = true
+++

Today scale_digits takes 0..=31 for any width. Answers (c) and (f) of message 0019. Red test: fraction_bits_fit_the_width.

Standalone: Release 3 of the designer (messages 0018, 0019): binary fixed point has one spelling
