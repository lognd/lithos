# Proof for chapter 15a: the stored record

Status: current | it belongs to the pages that name it

The rule is the one of 15a.4, with its words: a mark is *set* or *free*, and has a *rank*. A *step* is one program or one erase of the memory. Sections 2 to 4 are about saves that find a free mark whenever step 1 looks for one; section 6 is about the others.

## 1. Taken for granted

- **(a)** When the memory reports a step as finished, the words of this step *hold*: every later start reads the same from them. A step that is cut off or fails leaves its words *loose*: a start can read the old content, the new one or anything else, and the next start something else again. A word that no step touches stays as it is.
- **(b)** Zeros can be written over any content, any number of times. Words that hold zeros go on holding them when such a step is cut off.
- **(c)** A head that holds zeros never reads as the head that stood there before, whatever becomes of an erase that is cut off.
- **(d)** The checksum is right only for the words of one copy as they were written together. By chance it lets a loose copy pass once in 4,000 million times.
- **(e)** The numbers do not run over. A save adds at most `2 * marks + 1`, so 32 bits last for 8 million saves on a G474; its flash lasts for 20,000.
- **(f)** One layout alone writes the pages. Another one finds every checksum wrong and clears both pages, and when the first one comes back it can find an older copy whose marks a cut has left.
- **(g)** No write is under way when a start reads, and until it stops the core does what the program says. After a loss of power another run begins with a start.

A copy *holds* when all words of its record and its head do. The rank that a start reads from a page is that of its last set mark, if its checksum is right.

## 2. What the marks of a page can show

**Statement 1.** *At each moment the marks of a page are first some that hold zeros, then at most one that is loose, then erased ones that hold. Else the page is dead: its head holds zeros, and gets a new content only when all its marks have been erased to the end.*

A mark is begun by step 1 or 5 of a save only. Step 1 first writes the last set mark, as the start read it, to its end. So when a mark is begun, the one before it holds, and by the same argument all before that. If it is cut off, it is the one that is loose. The next run either reads it as set, and then writes it again before it begins another; or it reads it as free, and then it is the first one that this run begins. An erase begins when the head holds zeros, and the new head comes after its end. On an EEPROM the marks of the record are erased from the one behind the last set one down: one at a time, with erased ones behind it.

**Statement 2.** *Let `n` be the rank of the next free mark of a page as some start reads it. Until a step writes a mark of this page no start reads a rank above `n` from it.* For the marks that hold zeros are read as set by every start, and at most one more can show. That is the next free one, or one that this start has seen.

The two pages never show the same rank: a new number is one above a rank of the other page, and marks go up by two.

## 3. From the first mark on

Look at the first moment at which the first mark of some page, written by step 5, holds. From then on this is true:

> **I.** There is a page R whose copy holds, with a mark that holds, and its record may be given. From the other page O no start reads a rank above that mark; or the copy of O holds too, and its record may be given.

*May be given* means: it is the record of the last save that returned, or of a save after it that did not. By **I** each start finds a record that may be given: R always counts, and if O stands higher, its record is as good.

**I holds at that moment.** Step 4 had ended, so the copy holds. Its number is one above the next free mark of the other page, so by statement 2 that page shows less; if nothing was stored, both pages had been erased.

**Every step keeps it.** Let a start read page P as the record, and call the other one Q. P is R, or it is an O that stood higher; in both cases its copy holds.

1. Step 1 writes marks of P only, so **I** stays true while it goes on. When it has ended, the last mark of P holds, and Q can show nothing above it. For if both copies hold, every start reads the checksum of Q as right, and P has been raised above the next free mark of Q (statement 2). If only one holds, it is that of P = R, and by **I** Q showed no more before. So **I** is true with R = P, in its first form.
2. In step 2 nothing is stored, and the record of P is the one of the save that returns. From now on it alone may be given, and by **I** every start gives it.
3. In step 3 the marks of Q are not touched before its head holds zeros, so it shows no more than before. After that it is dead. Only then an EEPROM takes back marks of P, and its first mark stays.
4. In step 4 all marks of Q are erased, so it does not count.
5. In step 5 the copy of Q holds, and its record is that of the save under way. While the mark is loose both copies hold, and both records may be given. When it holds it stands above all that P can show, for its number was made so (statement 2). So **I** is true with R = Q. When the save returns, the record of Q alone may be given, and every start gives it.

A cut or a fault in any step leaves **I** as it was. A program that goes on after a fault knows of each page what the steps that ended have made of it. The mark that failed is the next free one, so statement 2 holds for what it knows. When the first mark of Q failed, it knows a page Q whose checksum is right and whose marks are free, and the next save raises P above it.

## 4. Before that moment

No save has returned by its end, for step 5 had not been reached to its end. None has returned by step 2 either: it asks for `done`, which is begun only when the first mark holds. So none of them has returned, and a start may give none, or any record whose save was cut off.

This is why step 2 looks at `done`. In this time the copy of a page that counts can be loose: its first mark was cut off and read as free, the next save wrote zeros over its head and was cut off too, and now both read well once. A save that ended with such a page would promise too much. Where `done` is set, the moment of section 3 has passed, and **I** holds.

## 5. What the search adds

`ref/store.py --search` visits every state that starts, saves, faults and cuts can lead to, with the facts of section 1 and nothing else. In an erase that is cut off it lets every word of the page read as it was, as erased, as zeros or as anything else, also a word that was erased before. It saves new records, the one that `load` has given and the one that was cut off last. It uses no statement of this proof. Of the states it finds none in which a start gives what it may not give; with a finite row of marks it asks this again from the first save on that returns after the gap of section 6.

## 6. When no mark is free

**The page that runs out is always the older one of the two.** Let N be the page that was written last, O the other one, and `m` the number of marks. The number of N is at least `2 * 1 + 1` above that of O, because O had a set mark when N was written. So the last mark of N ranks more than two above the last one of O, and N always gets above the next free mark of O before it is full.

**While O is still the record, the `done` of N is free.** If the first mark of N had held when it was written, every start would read N above O, whose marks nobody would raise any more. So that step was cut off or failed, and `done` comes after it.

Now a save finds O without a free mark and goes on. From its step 3 on **I** can fail, for a cut leaves the head of N loose while N could stand above O. Call the time from here on the *gap*.

**It ends when the first mark of a page holds that was erased to its end and written whole.** Its copy holds, and its number is one above the next free mark of the other page, so **I** is true with this page as R, as in step 5 of section 3. Every save that goes through step 5 to its end does this.

**In the gap no save returns by step 2.** That step asks for `done` and for a free mark. At the beginning of the gap O has no free mark and the `done` of N is free. A `done` is set only behind a first mark that holds, which ends the gap. And O gets a free mark only by an erase of the whole page, behind zeros over its head that hold: on an EEPROM step 3 leaves the marks of such a record alone. So what a save promises when it returns is true again from that moment on. In between a start can give the record of O, that of N, or none.

**No finite row of marks can do without a gap.** Let O hold the last record and N a copy whose last step was cut off. Some starts see N, others do not. To store a third record one of the two has to go. If N goes, its words become loose one after the other, and a start that still sees it whole must not give up O; it can know this only from a word that was written before, and this word can be cut off as well, so that it reads differently at the next start. Each such cut takes one word that only an erase brings back.

