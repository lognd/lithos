# 15a. How the store keeps its promise

Status: current | checked

Whatever cuts a save off, `load` gives the record of the last save that returned, or that of a save which was cut off since (15.7), with the one exception of 15a.5. This page says which bytes lie in the memory and in which order they are written. A program needs none of it; it is for whoever builds the store, checks it, or reads one with a debug probe.

## 15a.1 What you write and what you read

The program of 15.1 has saved `Setup(target: 40, gain: 10)`, then `Setup(target: 41, gain: 10)`. The two last pages of a G474 hold:

```text
page a  28 0a ff ff ff ff ff ff     the record
        01 00 00 00 1f a8 e3 26     the head: number 1, checksum
        00 00 00 00 00 00 00 00     done
        00 00 00 00 00 00 00 00     mark 0; behind it 252 free ones, ff
page b  29 0a ff ff ff ff ff ff
        04 00 00 00 88 8b 61 da     number 4
        00 00 00 00 00 00 00 00     done
        00 00 00 00 00 00 00 00     mark 0
```

Page b has the higher number, so the target is 41. The commonest mistake is a record that is too long:

```text
Q88003 region_capacity_exceeded: the record of `Log` has 1600 bytes, and a page of the store takes 1232
  --> log.qz:4:28
```

## 15a.2 What a page holds

- In this order: the record, the *head*, a word `done` and a row of *marks*, on a flash up to the end of the page, on an EEPROM eight. Each begins with a new *word*, which is what the memory writes at once: 8 bytes on a G474, one byte on an ATmega. The pages are the last two of the flash, a the lower one; in an EEPROM a begins at 0, and b stands behind its last mark.
- The record stands as it lies in the RAM (5.7), with zeros in its gaps. What is left of its last word is FF.
- **The head is a number and a checksum of 32 bits each, on every chip, with the low byte first.** The number has no sign.
- **The checksum is the CRC-32 of 14.7 over the text of the layout, the bytes of the record and the four bytes of the number.** The text is the declaration in one line without blanks and without a last comma, `Setup{target:u8,gain:u8}`. Behind the name of an enum or a layout in it stands what it has, `mode:Mode{off=0,slow=1}`, and every length and end of a range is a number.
- A mark, and `done` too, is *free* when it reads as erased and *set* when it reads as anything else. To set it the store writes zeros, which a flash takes over any content. Mark `i`, counted from 0, has the *rank* `number + 2 * i`.
- A word that the flash reports as broken makes the checksum wrong; as a mark it counts as set.
- A page has room for at least 100 marks, so a record on a G474 has at most 1,232 bytes, else it is `Q88003`.

## 15a.3 A start

It reads each word once and writes nothing. A page counts when its checksum is right and a mark is set. The record is in the page whose last set mark has the higher rank; if no page counts, nothing is stored.

## 15a.4 A save

1. It sets the last set mark of the record once more. If the checksum of the other page is right, it sets further marks of the record until the last one ranks above the next free mark of the other page.
2. It ends here if the record is the same, its `done` is set and it has a free mark.
3. It writes zeros over the head of the other page, then erases this page.
4. It writes the record there, and the head, with a number one above the rank of the next free mark of the old record.
5. It sets the first mark there: from now on this is the record. Then it sets `done`.

- **Every word is written, also one that reads right already.** It can be one that a cut has left halfway: then it reads right now and wrong at the next start. A driver that passes over equal bytes, as many do for an EEPROM, loses records.
- If nothing is stored, step 3 is done for page b and then for page a, and the record goes into a with the number 1.
- An EEPROM erases single bytes. There step 3 erases `done` and the marks of the other page, the last one first, then the marks of the record in the same way, from the one behind the last set one down to the second. If the record had no free mark, its marks stay.
- After a fault of the memory the program goes on, and knows of each page what the steps that ended have made of it. After a save that returned, the same record ends the next save before step 1.

## 15a.5 When the marks run out

A record that is written anew has new marks. Only a cut at the right moment uses any up: two while the head or the first mark is written, one while step 1 sets marks. On a G474 that is 0.2ms of the 25ms of a save; a cut in the erase uses up none.

- **If no mark is free, step 1 ends there and the save goes on.** It never refuses, but it is not protected: if it is cut off too, the record can be lost. From the next save that returns on the promise holds again.
- With 100 marks this takes 50 cuts of this kind while the same record stays. On an EEPROM step 3 takes the marks back, so eight are enough there.

## 15a.6 Why not simply two copies

The usual store has two copies, each with a number and a checksum, writes the older one and takes the newer one that is right. It can lose both. Save 2 is cut off in its last word. The next start finds its copy good, so save 3 erases the other one and is cut off too. Now the word of save 2 reads badly, and the start finds neither. Here a page is only believed when a mark stands behind it that was begun after all of its words were finished, and only given up when the other one is above it for certain.

## 15a.7 The bytes of `retained`

- A value of 15.6 lies in the RAM twice, one copy behind the other, each time with a check word of 4 bytes, low byte first: the CRC-32 of 14.7 over the text of its name and type, then the bytes of the value. They are the bytes of 15a.2, with zeros in the gaps of a layout, whatever the core holds there.
- The text has the full name, with what the run line hands over, and the type as in 15a.2: `motor(board.fan).tries:u8`. Two run lines that hand over the same differ in the place alone: if one of them goes, the other can find its value.
- A store writes the first copy with its check word, then the second. A store into a field or an element stores the whole value so. Every change is such a store: `=`, `feed` of a `hyst` or `debounce` (4b.4), and the new beginning with a mode (10b.3). The row that `debounce` counts is not kept: it begins anew behind a reset.
- The start takes the first copy that is right and stores it over the other; if none is right, both get the value of the text.

## 15a.8 What this rests on

- `ref/store.py` is the reference: from what a start has read it gives the record and the steps of each save, also the bytes of a head and the longest time of a save. `ref/store.txt` has 440 programs. Its search goes through every history of starts, saves, faults and cuts, however long: 14,195 states for a flash whose marks never run out, 87,278 for one with four marks, 230,598 for an EEPROM with three, and none against the promise. The proof is `ref/store_proof.md`.
- `ref/store_attack.c` has the rule written a second time. It gives the same results for 600,000 random programs. On a machine whose bits read at random where a cut left them it kept the promise in 30,000,000 starts, with two to nine marks. Of 47 wrong versions 31 lose a record in the search, 14 have wrong numbers, heads or times, which the vectors see, and 2 only wear the memory out sooner.
- To check in the documents and on the bench: a G474 programs zeros over a word that is not erased, also thousands of times (RM0440 3.3.7; the manual of the L4 with the same flash block [says so](https://www.manualslib.com/manual/1317428/St-Stm32l4x6.html?page=89) for once); its published faults 2.2.2 and 2.2.3; an ATmega writes zeros without erasing the byte first (EECR in DS40002061); a word with two wrong bits raises an interrupt that nothing masks (RM0440 3.3); 10,000 erases and the time of one (DS12288).
- Taken for granted: what the memory reports as finished is finished, so the reset for a low supply comes before the supply is too low to write; until it stops the core does what the program says; no write is under way when a start reads (15.2); the numbers do not run over, for no memory lasts for 4,000 million of them.

Not claimed: a record that outlives a tool which erases the whole chip; the last record after going back to a version with other fields: `load` can give none, or an older one of that version.
