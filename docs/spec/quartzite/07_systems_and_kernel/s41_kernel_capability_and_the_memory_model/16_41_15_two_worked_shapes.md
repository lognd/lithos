# 41.15 Two worked shapes

Status: current

```quartzite
#![profile(kernel)]                           // profile fact cores: 2; 41.4 replaces 21.1's Q34109 cross_core_resources_nested and Q34113 hold_on_cross_core_resource here
lockclass hdev_lock;
lockclass rfcomm_mtx inside hdev_lock;        // rfcomm_mtx may be taken while hdev_lock is held
type SecurityCfm = fn(&Conn) -> void effects(waits, acquires(rfcomm_mtx));   // no inside: waits/acquires means inside thread (41.3)

fn on_hci_event(h: shared Hdev class hdev_lock, cbs: []SecurityCfm) inside thread {
    hold h { for cb in cbs { cb(&h.conn); } }                    // hdev_lock then rfcomm_mtx: declared, ok
}
fn sock_connect(s: shared Session class rfcomm_mtx, h: shared Hdev class hdev_lock) -> void!Errno inside thread {
    hold s { hold h { try h.create_link(s.addr); } }             // rfcomm_mtx then hdev_lock: Q34116 lock_order_cycle
}
```

`Q34116 lock_order_cycle: rfcomm_mtx -> hdev_lock contradicts 'rfcomm_mtx inside hdev_lock' (edge from on_hci_event through SecurityCfm)`; the fix the upstream commit took is the fix the message proposes (take `h` first and drop `s` across the connect). Two `Hdev`s at once need `lock (h1, h2) by .addr` (`Q34118 lock_same_class_unordered` otherwise).

```quartzite
shared head: u32 lockfree;                // SPSC ring index, written by a handler, read by a task
fn poll(head: shared u32 lockfree) -> u32 {
    let a = head.load();                  // Q29101 ordering_unspecified: no ordering word; write head.load(.acquire)
    head.store(a + 1, .acquire);          // Q29102 ordering_word_not_admitted: .acquire is not a store ordering; write .release
    a
}
```

`poll` is a hand protocol on a bare `lockfree` object, so once the two errors are fixed (`head.load(.acquire)`, `head.store(a + 1, .release)`) it compiles with `ordering_waivers: 1 (hand protocol: head; 1 implicit)`; the generated `queue` of 21.1 is the std form of the same SPSC index and counts none. A plain `head = 3` is `Q29103 mixed_plain_marked_access`. A store-buffering shape (`a.store(1, .release)` then `b.load(.acquire)` in one thread, the mirror in another, each entering if it reads 0) compiles with `ordering_waivers: 2 (hand protocol: a, b; 2 implicit)` and is never reported clean: under LKMM both may enter, and the repair, `fence(.full)` between the store and the load, is the waiver's to justify, not the compiler's. On a profile with `cores: 2` and no lowering fact all of this is `Q29105 ordering_no_hw_lowering` when the contexts that name these objects sit on both cores; objects named from one core keep the compiler-barrier lowering.

---
