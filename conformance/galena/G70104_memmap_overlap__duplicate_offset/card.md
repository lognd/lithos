# `G70104 memmap_overlap` -- two fields at one offset

Status: current; red until the compiler checks it.

- Rule: Two fields of a regmap at one offset are `G70104 memmap_overlap` (6.8).
- Refuse (`refuse/src/main.gln`):
```galena
regmap Dup {
    a @ 0x10: u8 rw;
    b @ 0x10: u8 rw;                          // two fields at one offset
}
```
- Accept (`accept/src/main.gln`):
```galena
regmap Dup {
    a @ 0x10: u8 rw;
    b @ 0x14: u8 rw;
}
```
