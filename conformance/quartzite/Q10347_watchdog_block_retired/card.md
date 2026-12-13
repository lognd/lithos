### Q10347 watchdog_block_retired
Status: current

Rule: retired `watchdog .. check_in [..]` block (fix-it writes the `supervise` tree) (quartzite 21.4, 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink() { }
run blink() every 10ms deadline 10ms budget 5us;
watchdog board.iwdg every 250ms { check_in [blink]; }
```
Expected: `Q10347 watchdog_block_retired` at `src/main.qz:3:1`.

Fix (`accept/`): delete the block; the prelude's `supervise root` tree (CARDS Prelude) holds `leaf blink`.

Why this source: The s32 stage 1 row prints the block, `watchdog board.iwdg every 250ms { check_in [blink, ctrl]; }`; grammar.ebnf.md Refusals step 6 selects the code when the word at the failure point is `watchdog` starting an item.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
