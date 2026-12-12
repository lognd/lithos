Q34702 mask_source_shared_not_reinit
mask_source task writes a shared not reinit_on_fault, or calls a foreign block with writable data or writes a declared data symbol (41.10a)
fix: write the accepted form stated in quartzite 22.3, 23.3, 41.10a

Status: current. Stub: the defining section states the rule but gives no source spelling of the restart, mask_source and on_error constructs it refuses (reinit_on_fault, mask_source task, count store); a case would invent syntax.
