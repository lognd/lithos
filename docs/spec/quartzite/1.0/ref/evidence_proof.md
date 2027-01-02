# Proof for chapter 18

Status: current | it belongs to the pages that name it

What do the words PROVED, ASSUMED, TESTED, FAILED, LOOSENED and OFF promise, and why does the table of 18.4 keep it? The definitions here are those of `evidence_worlds.py`; the table is what `evidence.py` computes.

## 1. Worlds

A *world* says of every number whether it is true, of every missing fact whether it does harm, and of every row `r` two things: `held(r)`, a case of the sentence comes in which it is true, and `broke(r)`, a case comes in which it is false. A row is *good* in a world if it held and did not break. It is *grounded* there if the numbers that it reads are true, its missing facts do no harm and the rows that it rests on are good. The device on the bench is one world; nobody knows which.

Evidence takes worlds away. `E` are the worlds that are left:

1. an exact number is true, a promise is true if its conditions are, a computed number if all its parts are;
2. a run that counts and failed, or a check that says no: `broke(r)`. About such a row nothing else is believed;
3. a row without a case, or whose case comes, held or broke; one whose case never comes, or which the constants switch off, did neither;
4. a check that says yes: where `r` is grounded it did not break;
5. a run that counts and passed: where `r` is grounded, `held(r)`.

`A` are the worlds in which the assumptions are true: the numbers that are not sure, that the rows which were only tested are good, and what waivers say.

**Why a run speaks of the device at all (5).** This step needs three things. The run judged today's sentence: its image, its netlist and its test are those of today, the values of the constants in the test included; a run that was made with others speaks about another sentence, which no row has. The board of the run shows what a device does that has the same numbers: for the simulated board this is taken for granted (4c), for the real one it is so because it is such a device. And the numbers are those of the device: where one of them is not true, or nobody states it, the run was made on another board and says nothing. So line 5 holds where `r` is grounded, and there only.

**`E` and `A` have a world in common.** All numbers are true, nothing missing does harm, a row about which there is bad news held and broke, one whose case never comes did neither, every other row is good. This world meets every line above.

## 2. The table

*For every row, in the order of the list: FAILED means that it broke in all of `E`, OFF that no case of it comes in any world of `E` and the constants say so, PROVED that it is good in all of `E`, ASSUMED by its check that it is good in all of `E` and `A`, TESTED that it held in all of `E` and `A`, and in each case no stronger word is true.*

**Numbers.** A number is true in all of `E` if and only if everything at its bottom is sure, its conditions included. If one thing at its bottom is not, there is a world in which this thing and every number that hangs on it are false: the lines about numbers only lead from conditions and parts upwards, so no line is hurt. Two numbers that hang on each other can both be false. In the same way it is true in all of `E` and `A` if and only if nothing at its bottom is missing.

**Rows.** Let the claim hold for the rows above `r`, and let there be no bad news about `r`. The rows that `r` rests on are above it, so no line about them speaks of `r`.
If `r` is grounded in all of `E`, its check says yes, and its case comes or a run held, then `r` did not break and so is good: PROVED is right. If it is not grounded everywhere, take a world of `E` in which it is not and let `r` break there, or neither hold nor break. The lines about `r` still hold, those about its runs too, so `r` is not good in all of `E`, and PROVED would be wrong. If nobody knows whether the case comes and no run held, the world in which `r` neither held nor broke is in `E`. With `A` in place of `E` the same words give ASSUMED.
Where no check speaks, `r` can break in a world in which all else is as assumed, so neither PROVED nor ASSUMED is right. If a run passed, `held(r)` is true wherever `r` is grounded, so in all of `E` and `A` if and only if nothing that it needs is missing: TESTED. With one thing missing there is a world of `E` and `A` in which `r` is not grounded and did not hold.

**An entry of the policy.** The policy says how much somebody may give up. Who loosens an entry for a thing takes the demand away and not the fact: a row that the check calls broken is broken in all of `E`, so nothing can rest on it. LOOSENED is the word if the row broke, or is open, and without the demand there is no bad news about it. After a run that failed there is, so the word stays FAILED. Where nobody can tell whether the entry is kept, some worlds of `E` have the row broken: LOOSENED promises nothing about them, and nothing rests on it. `Brought up on a board` is such an entry: without a run nobody knows.

**Waivers.** A waiver adds to `A` what it names: a number, that a missing fact does no harm, or for a test that is left out what its run would have shown if it had passed, line 5 and nothing more. With all that is missing named the row held in all of `E` and `A`; with one thing left the world above shows that it did not. The table prints ASSUMED for such a row, a weaker word than TESTED: the run was not made.

**Rows that are off.** Such a row is good in no world, so nothing rests on it; it is not proved, and it stops nothing, for there is nothing that it could have promised.

**Every test.** A test has a row that names it alone, with no check: TESTED, FAILED or OPEN by the lines above. So a run that is missing is seen even where another test has answered a row for both.

## 3. What follows

1. *If the evidence is true, a proved row is good in the device. If the assumptions are true too, so is every row that a check has assumed; a row that is tested, or assumed because of a waiver for its run, held in it at least once.* The device is a world of `E`, or of `E` and `A`. A loosened row is broken in it, or nobody knows.
2. *What is missing never helps.* Without a line of evidence `E` is larger, and fewer rows are good or held in all of it. Two sorts of lines help when they are gone, because they speak against the program or the release: a run that failed, and a record whose day shows that the day of the release is wrong. (A test that is taken out of the program takes its row with it; that is another program and no missing evidence.)
3. *More good evidence never refuses what went out.* A number that becomes sure, a fact that is found, a run that passes take worlds from `E`, or move a line from `A` to `E`. A row that was good, or held, in all of `E` and `A` still does.
4. *No waiver covers a failed run.* A waiver takes no world away, and the row is good in no world of `E`.
5. *A run or a test that is left out stands for no number.* Both say something only where the row is grounded.
6. *A normal build speaks for the days that it names.* The day touches two things: a waiver ends, and a record is younger than the release. From the newest record that counts to the first end of a waiver that is needed neither happens, so a release on such a day says what the build says.
7. *A row depends on itself and on what it rests on.* No other line speaks of `held(r)` and `broke(r)`.

## 4. Taken for granted

- **(a)** A check that says yes is right, if what it rests on is true. The rules of the other chapters and their references are for that.
- **(b)** Nobody calls a typical value a limit, and a limit names all its conditions.
- **(c)** Two files with one hash are one file. A simulated board shows what the image does on a board with these numbers.
- **(d)** The list is whole: every rule of the language has a line, and the number of things that it looked at is right. A rule that miscounts its things and forgets one in the same step is not noticed.
