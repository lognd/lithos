The LIR verifier rule LV15 no longer asks for a mask restore before trap: a masked region may reach trap with the mask raised, and a path to ret without the restore is still refused.
