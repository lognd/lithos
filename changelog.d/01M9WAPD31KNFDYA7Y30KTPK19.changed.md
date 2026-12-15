quartzite-native: literal pool islands inside a function.

A function whose `ldr_pc` loads would reach past 1020 bytes puts its pending constants and address
words behind a `b` between two operations: a `block` row ending in `b`, a `pad` row if needed, a
`pool` row, then the rest of the block as another `block` row. A short function keeps its one pool
at the end, byte for byte as before. A body of dozens of `led.set` lines now builds; stage 9 reads
each island as a `pool` row of its function.
