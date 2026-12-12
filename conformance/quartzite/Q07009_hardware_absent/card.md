### Q07009 hardware_absent
Status: current

Rule: `<name>: <layer> <owner> has no <thing> (source <file or carry>); present on <where, if known>; <spelling that works here>` (quartzite 16.1a). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
fuses { bod: 4.3V }
```
Expected: `Q07009 hardware_absent` at `src/main.qz:1:9`.

Fix (`accept/`): name a brown-out reset level of the part (2.8 V).

Note: The stm32g474 option bytes have BOR levels near 1.7, 2.0, 2.2, 2.5 and 2.8 V; 4.3 V is an AVR level.
