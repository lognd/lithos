# Proof for chapter 9b: one transaction on an I2C bus

Status: current | it belongs to the pages that name it

The rule is the one of 9b.4, with its words. One *look* is one read of the flags, with all that the driver does about them.

## 1. Taken for granted

- **(a)** While the block is off it shows no flag and holds neither line. Switching it off forgets every flag, every byte and a start that was not made yet.
- **(b)** The block asks for a byte only as long as it needs one more of the number that it was given last, by a start or for a next piece; that number is 255 at most, and it fits into the register. It says *all sent* only when neither a stop nor another piece was asked for, *piece over* only when another one was, and *stopped* only behind its own stop. Behind *piece over* it holds the clock line low until it has the next number, and then it goes on without a start. It makes a stop that was asked for behind the last byte, and it goes to the next byte only when the part has acknowledged the one before; else it says *no acknowledge*. It does not go on receiving while the byte before has not been taken.
- **(c)** Each step of the block ends, or a part holds a line; then nothing goes on until the time is over.
- **(d)** A part in the middle of a byte lets go of the data line within nine clocks: at the next one that it sends, or at the place of the acknowledge. When the clock line has been high for half a bit, a start resets every part, in the middle of a byte too.
- **(e)** Nobody else touches the block or its two pins, and no part gives a clock of its own: it holds the clock line only from a moment at which it is low.
- **(f)** A part that has acknowledged its address stays until the stop. One that does not, because its supply failed or a long low clock made it start anew, gives ones, and no sentence below speaks of it.
- **(g)** The block reports a lost line or a start or stop at a wrong place only when there was one. Where a chip reports one that never was, a healthy transaction ends as `error.Bus`; sections 2, 3 and 5 hold all the same.
- **(h)** No bit lasts longer than the count allows for it, with its rise and its fall, and no look is shorter than it was counted.

Other contexts may run between any two steps of the driver. By (e) they change nothing but the time, and the ceiling of the bus keeps those away that would use it.

## 2. A transaction begins on a block that is on, idle and without a flag

*The block was on.* Then the transaction before ended well, for behind each other result it is off: the driver switches it off in the look that finds the error, or when the time is over, and nothing but the first step of a transaction switches it on. The result `ok` was given at the flag *stopped*. By (b) all bytes had gone or come by then, what had come was taken (section 3), and the flag was cleared in the same look. So the block is idle and shows nothing, and no part is in the middle of anything.

*It was off.* The driver has let go of both lines, seen the clock line high for half a bit, given clocks until the data line was high, and then switched the block on. By (a) nothing of an earlier transaction is left in it, by (d) every part takes the next start as one. If a line stayed low the block stays off, and the result is `error.Bus`.

## 3. `ok` means all bytes

The result is `ok` only at *stopped*. By (b) the stop comes behind the last byte of the last piece. The numbers of the pieces of one direction add up to its bytes: each is 255 while more than that are left, and the last one is the rest. What is left is counted at *piece over*, when by (b) each byte of the piece has gone or has come, and the last one that came is taken first. Besides, the driver compares: with a stop that came too early it gives `error.Bus`, so a mistake in these numbers cannot be a good result.

*Bytes that go out.* Each was handed over once and in its order, because the driver counts them from 0 and gives one for each time that the block asks. The last one was acknowledged, else the block had said *no acknowledge*, and in one look that goes before *stopped*.

*Bytes that come in.* If there are any, the last start is the one that reads, with their number. When there were bytes to send, it is written at *all sent*, so behind them and behind all their pieces. By (b) the block waits with each byte until the one before is taken. So when *stopped* shows, all but the last one have been taken in earlier looks, and the last one was taken in an earlier look or shows in the same one. Then it is taken first. This is why the order matters: a driver that asks for *stopped* first gives `ok` with a byte missing.

No byte of an earlier transaction is among them: by section 2 there was none in the block, and the driver begins with empty places.

## 4. An error has its cause in this transaction

`Nack` and `Bus` come from flags, and by section 2 none was there at the start. `Bus` without a start means that a line was low at this moment and nine clocks did not free it. `Timeout` is given only when the time is over. By (g) a `Bus` behind the start has its cause on the lines.

## 5. The time

In front of the start stand at most nine clocks and the waits for the clock line, each with a limit. Behind it stand at most as many looks as the driver counts. A look has no loop and stores at most three times. If nothing goes wrong, the transaction ends before the count does: by (c) the block always goes on or shows a flag, each flag is gone behind the look that answers it, and by (h) the count, which is that of 9b.3, is not over before.

## 6. What the search adds

`ref/i2c.py --search` lets the block, the parts that hold the lines and the driver take their steps in every order, with a missing acknowledge, a lost line, a wrong start or stop and the end of the time at every place, for any number of transactions one after another. Between a look and its answer the bus goes on. Its pieces have two bytes, and its transactions up to three in each direction. Of 12,050 states none breaks one of the sections 2 to 4, and none stands still while nothing went wrong. It uses the facts (a) to (g) and no sentence of the sections behind them.
