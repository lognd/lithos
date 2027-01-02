# 32. Error codes -- stage 5

Status: current

**Stage 5.** Layer: stage 5, HAIR (register access, field ownership, protected fields, proto conformance). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q51001 reg_write_to_ro` | `<field>` can only be read | error | 5 HAIR | 17.1 | row |
| `Q51002 reg_read_of_wo` | `<field>` can only be written; a read gives nothing useful | error | 5 HAIR | 17.1 | row |
| `Q51003 reg_burst_byte_read` | byte read of a burst register | error | 5 HAIR | 12.3, 17.1 | row |
| `Q51004 reg_access_on_channel_part` | register-level access on a part with channels | error | 5 HAIR | 12.3 | row |
| `Q51005 reg_rc_second_read` | second read of a read-to-clear register in one expression | error | 5 HAIR | 17.1 | row |
| `Q51006 reg_modify_on_flag_field` | modify on a flag-kind (w1c) field | error | 5 HAIR | 17.1 | row |
| `Q51007 reg_write_incomplete` | incomplete write | error | 5 HAIR | 17.1 | row |
| `Q51008 reg_reserved_encoding` | reserved encoding written | error | 5 HAIR | 17.1 | row |
| `Q51009 reg_write_unknown_field` | write of a field with unknown trust state | error | 5 HAIR | 17.1 | row |
| `Q51010 reg_field_requires_unmet` | group field requires not satisfied | error | 5 HAIR | 17.2 | row |
| `Q51011 timer_immediate_store_running_output` | store to an immediate-effect field of a running output | error | 5 HAIR | 13.1 | row |
| `Q51012 reg_reset_unknown` | `..reset` on a register whose fact file states no reset value (decision N14-L570) | error | 5 HAIR | 17.1 | row |
| `Q51101 reg_field_owned_by_group` | field owned by a group written directly | error | 5 HAIR | 17.2 | row |
| `Q51102 reg_field_not_owned_by_handle` | handle reaches a field it does not own | error | 5 HAIR | 17.1 | row |
| `Q51103 raw_mmio_owned` | raw access to a block that a fact layer describes and that a context, `runtime`, the `watchdog` line or a `Slots` owns | error, emitted from v1 | 5 HAIR | 17.1 | row |
| `Q51104 flash_write_outside_program` | flash write outside the `Slots` program sequence | error, emitted from v1 | 5 HAIR | 18 | row |
| `Q51105 w1c_set` | `.set(.f)` on a `w1c` field | error | 5 HAIR | 17.1 | row |
| `Q51106 write_order_violated` | write out of a group's `write_order` (or an unpaired `via(TEMP)` access) | error | 5 HAIR | 17.1 | row |
| `Q51201 txn_outside_proto` | driver trace with a transaction outside its proto | error | 5 HAIR | 12.3 | row |
| `Q51202 proto_rule_violated` | driver trace violates a cycle-layer rule of its proto (settle, ordering, turnaround); prints the refuting trace | error | 5 HAIR | 12.3 | row |
| `Q51203 hand_settle` | hand-written delay in a driver (fix-it: state the time as a settle rule of the proto's cycle layer) | error | 5 HAIR | 12.3 | row |
| `Q51301 reg_write_raw_int_to_layout` | raw integer written to a layout register | error | 5 HAIR | 17.1 | row |
| `Q51302 reg_access_width_undeclared` | access width the register does not declare | error | 5 HAIR | 17.1 | row |
| `Q52001 protected_field_plain_store` | plain write to a protected field | error | 5 HAIR | 18 | row |
| `Q52002 write_once_second_write` | write_once field written twice | error | 5 HAIR | 18 | row |
| `Q52003 lock_in_image` | debug lock or boot-image protection applied by the image's own code or held by a `fixed` record taken `from fuses` (16.1), or a release that takes a pin of `board_netlist.boot.debug` outside the debug function while `policy.debug` is `.locked` or a `bench(..)` step is required | error | 5 HAIR | 26 | row |
