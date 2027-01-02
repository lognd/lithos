# Proof for pages 4 and 5

Status: current | it belongs to the pages that name it

A *state* says which supplies are on. In a state a group of nets has *positions*: each output high, low or off, each contact open or closed, each pin of a processor as the reset left it or as the board says. In one position the *numbers* of the group are its resistances, the voltages of its supplies, the forward voltages of its diodes, the drops of its outputs, the voltages of its amplifiers and wipers, the current that each pin gives or takes, and what a part that blocks leaks, at each of its two ends a number of its own. Each number has a range. `f` stands for any voltage, any difference of two voltages, any current, and any sum of currents with fixed weights.

## 1. Taken for granted

- **(a)** Nothing moves: no current through a capacitor, no voltage across the inductance of a coil.
- **(b)** A resistor obeys `v = r * i` with one `r` of its range. The voltage of a diode never falls when its current grows. A diode that blocks lets at most its reverse current through and an open transistor its leakage, each from the higher to the lower of its two nets. From the first current of its table on its voltage is inside the table, below that between 0 and the largest of the table.
- **(c)** A pin gives or takes at most its leakage. It gives only while its net is below its supply, and takes only while its net is above ground. If its limit follows its supply, it may pass current to that supply with this drop, or it may not.
- **(d)** An output that is high is some resistance to its supply, one that is low some resistance to ground. If it gives (low: takes) no more than the current for which its level is stated, its drop is at most the stated one.
- **(e)** The numbers of the part files hold.
- **(f)** A supply that is off is at 0 V if a part or a regulator stands on it, at once or behind a fuse, and no more flows into it than all pins of the board leak together. If more flows in, it stays below its own largest voltage, for `leak_allowed` is a current at which its parts do not come to life. Without such a part it is a net like any other.

## 2. One number moves

**Lemma 1.** *While the same diodes conduct, `f` moves in one direction only when one number moves and the others rest.*
Put a source in the place of each diode that conducts and leave the others out. The equations are linear, and a resistance `x` stands in one of them alone, so by Cramer's rule `f = (a + b * x) / (c + d * x)`. The circuit has one solution for every `x`, so the lower part is never 0, and `f` rises all the way or falls all the way. In every other number `f` is linear.

## 3. The walk to a corner

A *corner* has every number at an end of its range, and a set of diodes that all carry a forward current in it. Whether the voltage at an open diode is possible is not asked.

**Lemma 2.** *For every real solution there is a corner with an `f` that is no smaller, and one with an `f` that is no larger.*
Start with the set `D` of the diodes that conduct. Move one number after the other towards the end in which `f` does not fall. If on the way the current of a diode of `D` comes down to 0, take the diode out: at this moment the circuit with it and the one without it have the same solution. Go on with the same number, towards the end in which `f` does not fall now. A diode leaves only once, and a number that has reached an end stays there. So the walk ends, in a corner.

**Lemma 3.** *If there is no corner in which the current of `l` is 0 or backwards and all others of the set carry current forwards, then `l` conducts in every real solution, and the corners without it can be left out.*
Suppose `l` does not conduct in one. Its voltage is then at most its largest forward voltage, so with a source of that voltage in its place its current is 0 or backwards. Walk as before with this current as `f`, downwards, and take out only the others: this ends in a corner that does not exist.
The corners that are asked here are those of all ends of the supplies, wipers and amplifiers together. A diode that conducts only at one end of a supply therefore stays in question at the other.

**Diodes with a small current.** Below the first current of its table a diode fits two descriptions: a voltage between 0 and the largest of its table with any forward current; and a current between 0 and the first with any voltage. Each of them, together with the table above that current, contains the truth. Both have numbers with ends, the lemmas hold in each, and the result is what both allow.

**Outputs.** By (d) an output is a resistance between 0 and infinity. Lemma 1 holds for it, and its ends are a wire and nothing at all. If by this no output of the group gives more than its stated current, and none is pushed by more than leakage, each stands at a drop between 0 and the stated one, which is a number with two ends. The result is what both allow.

**Nets that nothing holds** can be anywhere between ground and the highest supply of their pins, by (c), each connected piece for itself. No other net can be above every supply that touches its group or feeds one of its pins, nor below ground; what a corner gives beyond that is cut off, for a difference after it has been taken.

**A group with more than ten resistors.** Cut a resistor between two nets, and lead each half with the full resistance to a source with the voltage of the other net: no current and no voltage changes. That voltage is between ground and the highest supply of the group. So the solutions with any two such voltages contain the real one.

## 4. Supplies

Groups share no number but the voltages of the supplies. For the load of a supply, a sum over all groups, the walk of Lemma 2 goes through all of them at once, so one end of each supply counts for all of them. The current that a passive group takes from a supply does not fall when that supply rises. So the input current of a switching regulator, `v_out * load / (v_in * eta)`, is a convex function of `v_out` and of `v_in`, and largest at an end.

The voltage behind a list of diodes follows the highest of its sources. The voltages at which one source takes over from another, where the ranges of the two overlap, count as ends too.

The voltage behind a fuse or a switch depends on its load, and the load on that voltage. The first round takes the largest current that the part may carry; if the load is larger, the board is refused. The second round takes the load that the first has found. Both contain the truth, so the second does.

**A supply that is off.** The first round takes each one at 0 V and finds the current `i` that flows into it. If it can rise by (f), the next rounds take it at 0 V and at `i * r` too, `r` being the least resistance of a way of resistors from it to ground. This way takes `1 / r` for each volt by which the supply rises, and every further part of the circuit can only add to that. So at `i * r` nothing flows in any more. Without such a way it is the highest supply that is on. One that can rise can feed others, so the rounds go on until none rises further.

**Nothing flows into the highest supply of a group.** No net of the group is above it, and every current goes downhill. Where the leakage at the ends, each taken by itself, would push a current into it, 0 is taken.

**A part as a whole.** What its outputs give together is a sum over groups that share only the voltages of the supplies, so it is at most the sum of what each group gives at most. The same holds for what they take, and for what flows into its pins beyond their limits.

**A linear regulator** burns `(u - v) * load`. The load does not fall when `v` rises, so the smallest `v` with the load at the largest is no less than the truth.

What flows out of a supply at least has two lower bounds: one sum over all groups in which every regulator passes current backwards as it does forwards, and one in which a regulator or a diode passes nothing back. The larger one counts, less what the diodes in front of a higher supply let back.

## 5. States and positions

All are tried. A pin of a processor is in one of its two conditions for itself, whatever the others are in, because a program sets its pins one after the other and may never set some of them. A transistor counts as open while no program drives its gate, if the net of the gate is marked safe: that this net is then at its off level is a rule of its own (4.7), and a gate that hangs on the transistor itself is left out of this.

A limit that follows a supply, and a level that does, are compared at one and the same voltage of that supply.

## 6. Not shown

That the numbers of the part files are right; what happens between two settled states. One case of this is known: while a supply behind a switch rises, a select that is pulled to it can read low for a moment, and two outputs on one line may then hold it down. `ranges_attack.c` knows none of these lemmas: it solves the whole board at once, with real curves of diodes and outputs.
