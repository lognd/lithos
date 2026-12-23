Status: current; stub (decision N14-L919; unit twin `one_role_stated_and_the_other_pin_unread_is_still_unread`)

Rule: one pin of a part states `role: reset`; another input pin states none. The second pin is still unread, so the part leaves E16 `unproved: net_class_unread:<part>`.

Expected: `unproved: net_class_unread:s`, once.
