### Q26409 control_loop_without_net
Status: current

Rule: margin require on a loop with no net.tf factor and no loop_nets waiver (34.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: needs a plant and controller (`plant.to(..)`, `closed_with(k)`) the card elides; a hand plant raises `Q26309 model_hand_plant_unlinked` too. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
