// NOT BUILT, NOT CHECKED. The hello, world task of quartzite first programs 3, kept as text because this
// toolchain cannot build it. `qz` does not read this file. Replace the claim and the task in hello.qz with:
let uart = board.usart1.claim(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);
let (tx, rx) = uart.split();                        // qz: not built: `(` (a tuple let), hello.qz line of this let
task greet(out: Usart<Tx>) { out.print("hello, world\n"); }   // qz: not built: the parameter type `Usart<Tx>`
run greet(tx) every 1s budget 200us;
// Not reached yet, so unknown: `print` itself, the string literal as flash data, `{x}` interpolation.
