Q82108 fault_slot_bound
vector slot <n> of the image is bound to <row>, not to the vector stub of @rt.panic.enter
fix: bind NMI and HardFault to the panic vector stub

Status: current. Stub: the trigger is a fact of the linked image (vector table); needs an image fixture, which 11.11 does not define.
