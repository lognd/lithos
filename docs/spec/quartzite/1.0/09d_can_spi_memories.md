# 9d. CAN, the steps of SPI, memories

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

This page has the drivers that page 9b leaves out: CAN, one transaction on SPI step by step, a serial flash, and the copy hardware. At its end it says what 1.0 has no driver for.

## 9d.1 What you write and what you read

A node that sends what it hears under another id:

```quartzite
let (can_tx, can_rx) = board.fdcan1.claim(bitrate: 250_000, filter: 0x200..=0x20F).split();

shared lost: u16 = 0;

task echo(tx: Can<Tx>, rx: Can<Rx>, lost: shared u16) {
    match rx.read() {
        ok(f) => { tx.send(0x210, &f.data[..f.len]) catch { miss(lost); }; },
        none => {},
        _ => miss(lost),
    }
}

fn miss(n: shared u16) { lock n { n = n +| 1; } }

run echo(can_tx, can_rx, lost) every 150us budget 40us;
```

The shortest frame lasts 188us at this rate, so none is missed.

The commonest mistake is a clock that is too rough for the bus:

```text
Q06106 can_bit_timing_unreachable: at 250 kbit/s this bus bears an error of 0.98 percent, and the clock of the board can be off by 1 percent
  --> echo.qz:1:24
1 | let (can_tx, can_rx) = board.fdcan1.claim(bitrate: 250_000, filter: 0x200..=0x20F).split();
  |                        ^^^^^^^^^^^^^^^^^^
  = fix: give the board a crystal, and the processor `clock: crystal`
```

## 9d.2 CAN

- **The setting.** `bitrate:` is divided so that the most room is left between the error that the bus bears and that of the clock (`ref/rates.py`, 9.8). One step of the bit is kept for the way over the line. The place in the bit at which a level is read, `sample_point: 75%..=87.5%`, may be left out. With it no setting bears more than 0.98 percent, so an inner oscillator that is good to 1 percent is refused.
- **The length of the line.** A signal has to reach the farthest node and come back before the level is read. The report prints the time that the setting leaves for that; each metre takes 10ns of it, and the chips that drive the line take their part.
- **The frames** have an id of 11 bits and up to eight bytes. An id above `0x7FF` in `filter:` or `send` is `R10213 form_of_later_version`. Frames of others with ids of 29 bits, requests without data and frames in the FD format are dropped, and no error tells of them. `filter:` names the ids that come in; without it all do.
- `can_tx.send(0x210, &bytes)` puts a frame into a free buffer and does not wait. A G474 has three, an id that is lower goes first. `error.Full`: no buffer is free. `error.Off`: the node has left the bus.
- **Frames of one id leave in the order in which they were sent.** Of two with one id the lower buffer goes first, so a frame whose id waits already goes only into a buffer behind it. If the free one lies in front, `send` gives `error.Full`, and the next try finds another place.
- That a frame is in a buffer does not say that anybody has received it. It cannot be taken back, and after a time without a bus it goes out as if it were new. So a value that gets old carries a count or a time in its bytes.
- **Two nodes must not send one id.** Both frames would go on at once, and the first bit in which they differ breaks both. Nothing in a program shows this.
- `can_rx.read()` gives the oldest frame, with `f.id`, `f.len`, an `int<0..=8>`, and `f.data`, or `none`. A G474 holds three that were not read. Three short frames follow each other in 0.6ms at 250 kbit/s, so a task that looks less often reads until `none`, or has a `filter:` that keeps the others out. `error.Lost` comes once when a frame was lost, before the next one.
- `can_tx.state()` is `.ok`, `.passive` after many errors, or `.off`. From `.off` the driver starts the way back at once. It needs 128 pauses of 11 free bits: 5.6ms at this rate when nobody else sends, and some 60ms on a full bus, where each frame counts as one of them.
- A node that is alone tries its frame again and again and stays `.passive`. When the bus is back the frames go out.

## 9d.3 One transaction on SPI

1. **First the clock line goes to the rest level of this part,** with the speed and the edge that its file names. Meanwhile no part is selected.
2. Then its select line becomes active. The other way round the part would take the step of the clock line for its first bit, whenever the part before it rests at another level.
3. The driver looks at the block again and again. If a byte has come, it takes it. Then it gives the next one, if the block has room **and fewer bytes are under way than the block can hold when nobody takes them:** four on a G474, eight on an RP2040, one on an ATmega. For a byte that is only wanted it gives `0x00`.
4. When as many bytes have come as were given and the block says that nothing moves, the select line is let go.

- However long a context above interrupts the driver, no byte is lost: each one that is under way has its place. The clock stands still meanwhile.
- A transaction ends by itself, for SPI waits for nobody. It has no error: a part that is not there gives ones or zeros, and only its identity or a check sum shows it (9a.5).
- Two parts on one bus need no word about each other, also when their clocks rest at different levels.

## 9d.4 A memory on a bus

`let log = board.log.claim(sck: 20MHz);` claims a serial flash, a `SerialFlash`. `log.erase(sector)`, `log.write(at, &bytes)` and `log.read(at, &mut buf)` give `void!MemoryError`.

- While the chip erases or writes, the bus is free, and the task waits (11.7); the driver asks the chip once in each tick. An erase can take 0.4s.
- A limit around the call ends the wait. What the chip has begun it finishes, and the next call waits for that. But a `write` over several pages sends one page after the other: the pages that were not sent yet stay unwritten.
- A write goes over the ends of pages by itself. Then it is read back: `error.Failed` when the place was not erased or no longer holds. It is also `error.Failed` when the chip is busy for longer than its file says, as one that is gone seems to be.
- An address behind the end is `error.Range`; a chip that did not start `error.NoDevice` (9a.4). A chip that still erases when the processor starts anew does not give its identity, so it is `NoDevice` until the program calls `log.start()`.

## 9d.5 The copy hardware

It moves bytes between a block and the memory without the core. Transfers are on page 7, rings on page 7b. A ring, and a port with `idle:`, take a channel by themselves: the first free one that serves the block. If none is left it is `Q03305 dma_channels_exhausted`, and the message says who has each. `let ch = board.dma1.ch3.claim();` takes one for transfers of your own.

## 9d.6 What 1.0 does not have

- A part file describes what is read, such as a sensor. Displays, DACs and port expanders, to which a program writes, have no driver in 1.0, and no claim gives a bare bus to write one. The way left is a block of your own with its registers (16.4).
- Serial ports: no RTS and CTS, and no call that waits until the last byte is out.

## 9d.7 What this rests on

- `ref/spi.py` is the reference for 9d.3, with 330 programs in `ref/spi.txt`. Its search goes through every order of the steps of driver and block, for queues of one, two and four bytes: in 8,959 states no byte is lost and no select line is let go early.
- `ref/spi_attack.c` has the driver a second time, and a bus with two parts, one that rests low and one that rests high, which hear every edge. In 900,000 calls, with interruptions at every place, no byte was wrong. A driver that gives a byte whenever there is room stands still in nearly half of the calls, because a byte is lost; one that selects the part first has wrong bytes in a fifth. The two agree on 300,000 random programs, and each of 21 wrong versions is found.
- `ref/ports.py` is the reference for the order in 9d.2: in all 16,384 orders of seven steps the frames of one id leave as they were sent. The settings are those of `ref/rates.py`.
- To check: RM0440, chapter SPI (how many bytes the block holds, the busy flag behind the last edge, that the clock line keeps its level while the block is off) and FDCAN (three buffers each way, which of two equal ids goes first, which buffer is the next free one); the data sheets of the RP2040, 4.4, and of the ATmega328P, chapter SPI; ISO 11898-1 for the two bounds of the clock error and the way back from `.off`.

Not claimed: that a frame which has left the chip was understood; that a part on SPI is there; anything about a bus on which two nodes send one id.
