# 9b. Ports and buses

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

This page says how bytes leave and enter the chip through serial ports, SPI and I2C: what the program calls, what can be lost and who finds out, and how long it takes. CAN, the steps of SPI, memories and the copy hardware are on page 9d; a sensor is read as 9a.4 says, and page 16a shows how to write its file.

## 9b.1 What you write and what you read

A console that takes a number of turns, one in each line:

```quartzite
use std.text.{number};

let (tx, rx) = board.usart2.claim(baud: 115_200, frame: .8n1, tx_queue: 64, rx_queue: 160).split();

task console(tx: Usart<Tx>, rx: Usart<Rx>, turns: shared u16) {
    static line: [32]u8 = .zero;
    match rx.read_line(&mut line) {
        ok(n) => {
            match number(&line[..n], u16) {
                ok(v) => { turns.set(v); tx.print("{v} turns\n"); },
                _ => tx.print("a number, please\n"),
            }
        },
        none => sleep(10ms),
        _ => tx.print("once more, please\n"),
    }
}

run console(tx, rx, turns) background;
```

The commonest mistake is a port that knows its speed only:

```text
Q07206 serial_frame_missing: the claim does not say how a byte looks on the line
  --> console.qz:3:16
3 | let (tx, rx) = board.usart2.claim(baud: 115_200).split();
  |                ^^^^^^^^^^^^^^^^^^
  = fix: frame: .8n1, as nearly every terminal has it
```

## 9b.2 Serial ports

| Key | Without it | |
|---|---|---|
| `baud: 115_200` | must be there | bits a second, right to 2 percent, else `Q06101 clock_baud_unreachable` (9.3). `115_200 +/- 2.5%` allows more. Both sides together may be 3.75 percent apart at most with `.8n1`: to a port that is 2 percent off belongs one that is right to 1.75 |
| `frame: .8n1` | `Q07206` | data bits, parity `n`, `e` or `o`, stop bits |
| `tx_queue: 64` | `Q07211 serial_queue_missing` in a program that sends | how many bytes can wait to go out |
| `rx_queue: 160` | `Q07211` in one that receives | how many can wait until the program reads them |
| `idle: 10bits` | pauses mean nothing | the pause that ends a frame, in bits of this port, for `read_until_idle`; `Q07009` for a port that cannot see one |

`split()` gives each half to a task of its own, a `Usart<Tx>` and a `Usart<Rx>`.

| Call | What it does |
|---|---|
| `tx.print("{v} turns\n")`, `tx.write(&bytes)` | puts all bytes into the queue, and waits when it is full, at most for as long as its own bytes need: 5.6ms for 64 at 115,200. It ends by itself, because the port sends whether somebody listens or not |
| `rx.read()` | gives the next byte, or `none` |
| `rx.read_line(&mut buf)` | gives how many bytes the next whole line has, for a `buf` of 32 an `int<0..=32>`, so `buf[..n]` needs no test; the line lies in `buf` without its end; `none` while it is not whole. `\n`, `\r` and both together end a line |
| `rx.read_until_idle(&mut buf)` | the same for what came in front of a pause of `idle:` |

- The three reads do not wait. A task looks again and again and reads each time until `none` comes, for several short lines can arrive between two looks.
- **The queue has to hold what comes between two looks, and one line that is not whole yet.** In 10ms 118 bytes come at 115,200 with 2 percent, and with a `buf` of 32 that makes 150. With less it is `Q07217 serial_queue_too_small`, and the message names the number that holds. The time between two looks is the period of the task and its response time, in the background the `sleep` between them. The background has no response time: there the number is the least, and more room pays for the tasks that hold it up.
- **A lost or broken byte is an error, given once.** `error.Lost`: the queue was full, or nobody emptied the port in time. `error.Frame`: a stop bit is missing, by a wrong speed or a line that is held low, or the looks at one bit disagree, by noise. `error.Parity`. `read` gives it at its place among the bytes.
- **For a line the error comes at the end of this line, and in its place.** All its bytes go, and the next line that is given is whole. `error.TooLong` does the same for a line that is longer than `buf`. So a cable that is plugged in spoils the first line that is typed, and the program hears of it when that line ends.
- Errors that come before the program has read the first one are one with it, and so is all that came between them.
- The first line after the start can be the tail of one: of `1500` the port may have heard `500`. A program for which that matters drops it, or asks for a check sum.
- A net that the board binds `as usart2.de` switches the driver of an RS-485 line on a bit before the first byte and off behind the last stop bit, without a word in the program. If the board leaves the receiver of that chip on, the port hears its own bytes too, and the program has to read past them.

## 9b.3 SPI and I2C

- **A program holds no bus.** It claims parts and memories by their names (9a.4), and each call is one *transaction* or a few. Meanwhile nobody else is on this bus: no context up to the ceiling of the bus runs (12.4). Two parts on one bus need no word about each other.
- **The driver moves the bytes itself, on both buses.** This is processor time of the task, and it stands in its budget. A context above the ceiling may interrupt it at any place: the clock of the bus stands still so long, and no byte is lost on the way. An interrupt for each byte would free nobody: no other context may run.
- So a call is work and not a wait (11.7), and no `within` cuts it off. But it holds the bus: in a handler it is `Q34001 effect_waits_in_interrupt`, in a lock `Q34006 effect_waits_in_lock`. A background task needs a wait beside it, such as `sleep`.
- **`ok` means that every byte was acknowledged or taken from the bus. It does not say that the part was awake.** Behind its address nothing shows that a part is still there: one that loses its supply in a read gives ones, and they look like a value. What a part file gives against it (16a.2):
  - a check sum, where the part has one: `error.Checksum`;
  - `timeout:`, the shortest time for which a low clock makes the part start anew. The longest time for which contexts above can interrupt a transaction on this bus (the sum in `W_h`, 12.3) has to stay below it, else `Q34512 bus_pause_too_long` at the claim, with both numbers;
  - `recheck:`, a register that the start has written. A part that can fall back into its reset mode is asked for it at each `read()`; another value is `error.NoDevice`, until `start()`.
- Behind an error of a write nobody knows whether the part has taken it. Write it again, or call `start()`.

**SPI.** `sck: 8MHz` stands in the claim of the part: the clock is never faster. Without it `Q07208 sck_missing`, above the limit of the part `Q03512 elec_spi_clock_above_max`. An STM32G474 at 170 MHz makes 5.3 MHz of it, and 15 bytes take 23us. The level at which the clock rests and the edge that counts stand in the part file, the level that selects the part in the board file. SPI has no acknowledge, so a call gives no error of the bus. The steps are in 9d.3.

**I2C.** `let i2c1 = board.i2c1.claim(speed: 400kHz);` counts for all parts on the bus, because each of them hears everything. The clock is never faster than `speed:`. Without it `Q07207 i2c_speed_missing`; a part that is slower is `Q03516 elec_i2c_speed_above_part_max` at its claim, a pull that is too weak for this speed `Q03517 elec_bus_rise_time`.

**The longest time of a transaction on I2C** is one bit for each start and stop and nine for each byte and each address; a bit lasts as long as the slowest clock makes it, and longer by the rise and the fall of the line (cuprite 6.8). For each byte comes the pause that the part file allows. Six bytes from a register are 84 bits: 0.21ms at 400kHz, 0.26ms with 300ns for each edge. The driver counts its looks at the block for the fastest clock of the processor, so it never gives up too early. Chapter 12 counts them for the slowest, with what stands in front of the transaction (9b.4, step 1).

## 9b.4 A transaction on I2C

1. **The bus is free before it begins.** If the block is on, the last transaction ended well, and the next one starts at once. If it is off, the driver takes the two lines by hand: it lets go of both, waits until the clock line has been high for half a bit, and gives a clock for as long as the data line is low, nine at most, each low for 1.3us at least. It waits for the clock line as long as the pauses in the part files allow, and 10us more. Then the block gets its lines back in every case. If both are high it is switched on; else it is `error.Bus`, and the block stays off.
2. It writes the start, with the number of bytes. The block of a G474 counts to 255. More bytes in one direction go in pieces of 255, in the same transaction: no start and no stop stands between them.
3. **Then it looks at the flags again and again, and answers what one look shows in this order:**
   - a line was lost to somebody else, or there was a start or a stop at a wrong place: `error.Bus`. No acknowledge: `error.Nack`. With either it switches the block off, and nothing else;
   - a byte has come: it takes it;
   - a byte is wanted: it gives the next one;
   - all are sent and some shall come: it writes the start that reads;
   - a piece is over: it writes the number of the next one;
   - the stop was made: it clears this flag, and the transaction is good if all bytes have come and gone, else `error.Bus`, and the block is off.
4. **When the time is over and a look has not ended the transaction, it switches the block off:** `error.Timeout`.

What follows from it:

- Each transaction has one result, within its time. It is good only if every byte was acknowledged or has come, all of this transaction, be it 2 or 300.
- Behind every error the block is off. A block that is switched off has no flag and no byte, so the next transaction finds nothing of this one.
- A processor that was reset in the middle of a read leaves a part that still holds the data line. The block is off after a reset, so the first transaction frees it.
- Why nine clocks: a part lets go of the data line at the next one that it sends, at the latest where the acknowledge stands. Then it hears the next start.
- The order in 3 matters: the last byte and the stop can show in one look.

- A G474 can report a start or a stop at a wrong place that never was (its published faults). Then a healthy call is `error.Bus`, and the next one works.

## 9b.5 What this rests on

- `ref/i2c.py` is the reference for 9b.4, with 420 programs in `ref/i2c.txt`, among them 255, 256 and 300 bytes. Its search goes through every order of the steps of driver, block and part, with a missing acknowledge, a lost line and the end of the time at every place, and pieces of two bytes: 12,050 states, and what follows from 9b.4 holds in all. The proof, with what it takes for granted, is in `ref/i2c_proof.md`.
- `ref/i2c_attack.c` has the driver a second time, with a block and a part that make the two lines, in quarters of a bit. Of five million calls, half of them with a fault, none was good with a wrong byte as long as nothing else pulled at a line. Each error had the cause that it names, no healthy call ran out of its time, and none lasted too long. **Where something did pull at a line, one good result in 13 had a wrong byte,** and no driver can see that.
- `ref/ports.py` is the reference for the reads and the queue of 9b.2, with 400 programs that it shares with 9d.2. In 50,000 ports that received without a pause the smallest queue lost nothing.
- The two programs for each of them agree on 300,000 random ones, and each of 42 and 33 wrong versions is found. The settings of 9b.2 are those of `ref/rates.py` (9.8).
- To check: RM0440, chapters I2C (switching the block off, the order of the flags, the pieces) and USART (the pause, the noise flag, the driver of an RS-485 line, the 3.75 percent); UM10204, 3.1.10, 3.1.16 and the 1.3us; ES0430, 2.15.2, the wrong report of a start or a stop.

Not claimed: that a part on I2C was awake when it was read, or that a byte is right when something else pulled at a line while it came: only a check sum shows either; two chips that both give the clock on one I2C bus; that a byte that has left the chip was understood.
