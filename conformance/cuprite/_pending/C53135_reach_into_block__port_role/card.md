Status: pending

Rule: Instances (7.3, decision N14-M247): `ch.din.sig` names a role of a port of the instance `ch` and is accepted.

Gap: grammar gap and netlist gap. A port role of a module instance as a net member is not built: the module body is not read for its ports (`module` stays in `skipped`), so the member compiles to `not_built` and the accept run cannot pass. The same gap holds `C50101_unconnected_pin__module_signal_role` out of the run. Moves to `conformance/cuprite/C53135_reach_into_block/accept` once module ports are read.
