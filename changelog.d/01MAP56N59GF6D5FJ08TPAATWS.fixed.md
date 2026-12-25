A return inside a lock now restores the interrupt mask before it returns, and the LIR verifier refuses any path from a mask raise to a ret or trap without the restore.
