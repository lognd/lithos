Status: current; stub (decision N14-L919; unit twin `a_sensor_reset_with_no_role_is_unread_once_per_part` in crates/cuprite/cuprite-board/tests/e16.rs)

Rule: a part of class `sensor` whose reset input states no `role`, on a net with no testpoint, connector, port or boundary scan, leaves E16 `unproved: net_class_unread:<part>`. The class of the part does not matter.

Expected: `unproved: net_class_unread:s`, once.
