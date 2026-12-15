quartzite-native: frames share slots by liveness.

A value read outside the block that makes it, a parameter and a block parameter keep a slot of
their own; every other value shares temporary slots with the values of its block that are no
longer read, so a body of hundreds of values lowers in a small frame. A frame past 508 bytes takes
more than one `sub sp`/`add sp`. More than 255 words of values alive at once is refused as
unsupported, not miscompiled. The next limit of a long task body is the literal pool, one `ldr`
reach (1020 bytes) from its first use.
