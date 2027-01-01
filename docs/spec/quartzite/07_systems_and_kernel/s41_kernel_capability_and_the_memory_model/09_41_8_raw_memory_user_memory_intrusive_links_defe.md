# 41.8 Raw memory, user memory, intrusive links, work items

Status: current

- **Raw.** `raw<T> at space` is a pointer with provenance from a named region; arithmetic must be proved in-region or is `try p.offset(n) -> raw<T>!OutOfRegion`; a dereference needs proved alignment and initialization or an `unsafe { }` block (counted); an integer becomes a pointer only through `region.at(addr)` (`Q29202 provenance_from_integer` otherwise); there is no null, only `?raw<T>`. `raw` is also the honest spelling of today's `unsafe mmio` aliasing.
- **User memory.** `user` is an address space (24.1); `User<[]u8>` cannot be dereferenced, only `copy_from` and `copy_to` (a named cross-space copy returning `void!Fault`, effect `user_access` and so `sleeps`), refused inside `lock` by the existing `Q34007 effect_sleeps_in_lock`.
- **Intrusive links.** A field `link: Link<Node.link>` and `list<Node via .link>`; `link.owner()` is `container_of` with the offset from the layout, typed. Membership is a borrow of the node: releasing a linked node is `Q49201 intrusive_released_while_linked`.
- **Work items.** `Work<T>` is linear: `queue()` lends it to the work queue; `cancel()` returns `?Work<T>` (none while running); only `cancel_sync()` (`waits`) is guaranteed to return it; freeing a struct while its work is lent is a linear-value or borrow error already (`Q43007 handle_not_given_back`).

