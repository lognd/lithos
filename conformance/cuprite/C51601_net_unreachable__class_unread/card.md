Status: current; stub (decision N14-L919; the unit twins are in crates/cuprite/cuprite-board/tests/e16.rs)

Rule: E16 (decision N14-L919): the trigger is a pin, not a class. A signal pin that is an input, or that states neither an input fact nor a `drive`, with no `role`, in no `af`, `interfaces`, `i2c_target`, `spi` or `pin_roles` entry and on no bus net, whose net has no testpoint, connector, port or boundary scan, leaves E16 `unproved: net_class_unread:<part>`, printed once per part whatever its class.

Expected: `unproved: net_class_unread:<part>`; no refusal.
