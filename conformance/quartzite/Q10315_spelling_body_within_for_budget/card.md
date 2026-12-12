### Q10315 spelling_body_within_for_budget
Status: current

Rule: `within d` on lock, atomic or on_panic body instead of `budget d` (quartzite 2.6, 21.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
task guard() { atomic within 2us { } }
run guard() every 10ms budget 5us;
```
Expected: `Q10315 spelling_body_within_for_budget` at `src/main.qz:1:23`.

Fix (`accept/`): write the CPU bound as `budget 2us`.
