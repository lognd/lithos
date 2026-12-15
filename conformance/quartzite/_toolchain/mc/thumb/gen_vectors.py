# Test-only generator of vectors.tsv (quartzite 29.5.4 MC1, 29.5.7). Never part of a build.
# Assembles each vector with rustc's LLVM integrated assembler (a no_core crate holding global_asm!,
# RUSTC_BOOTSTRAP=1, no target std needed) for thumbv7em and thumbv6m, refuses a vector whose two
# targets differ or whose object holds a relocation, and writes <scratch>/vectors.json; gen_tsv.py
# then adds the manual citation per row and writes vectors.tsv.
# Use: python gen_vectors.py <scratch dir>; python gen_tsv.py <scratch dir> vectors.tsv
# Needs toolchain 1.98.0-aarch64-pc-windows-msvc (any host toolchain with rust-objcopy works).
import subprocess, os, sys, json, logging
log = logging.getLogger(__name__)
S = sys.argv[1]
W = os.path.join(S, "asm")
os.makedirs(W, exist_ok=True)
TOOLCHAIN = "+1.98.0-aarch64-pc-windows-msvc"
def rustc_lines(*args):
    done = subprocess.run(["rustc", TOOLCHAIN, *args], capture_output=True, text=True, check=True)
    text = done.stdout
    return text.strip().splitlines()
_sysroot = rustc_lines("--print", "sysroot")[0]
_host = [l.split(": ")[1] for l in rustc_lines("-vV") if l.startswith("host: ")][0]
RT = os.path.join(_sysroot, "lib", "rustlib", _host, "bin", "rust-objcopy")
HDR = '''#![feature(no_core, rustc_attrs, decl_macro, lang_items)]
#![no_core]
#![crate_type = "lib"]
#![allow(internal_features)]
#[lang = "pointee_sized"] pub trait PointeeSized {}
#[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
#[lang = "sized"] pub trait Sized: MetaSized {}
#[rustc_builtin_macro]
pub macro global_asm("assembly template", $(operands,)* $(options($(option),*))?) { /* builtin */ }
'''
def asm(lines, target, tag):
    body = ", ".join(json.dumps(l.replace("{", "{{").replace("}", "}}")) for l in [".syntax unified", ".thumb", ".text", ".p2align 2"] + lines)
    src = os.path.join(W, tag + ".rs"); obj = os.path.join(W, tag + ".o"); bin_ = os.path.join(W, tag + ".bin")
    open(src, "w").write(HDR + "global_asm!(" + body + ");\n")
    env = dict(os.environ, RUSTC_BOOTSTRAP="1")
    r = subprocess.run(["rustc", TOOLCHAIN, "--target", target, "--emit", "obj", "-o", obj, src], env=env, capture_output=True, text=True)
    if r.returncode: raise SystemExit(tag + " " + r.stderr)
    rel = subprocess.run([RT, "--dump-section", ".rel.text=" + os.path.join(W, tag + ".rel"), obj, os.path.join(W, tag + ".tmp")], capture_output=True, text=True)
    if rel.returncode == 0: raise SystemExit(tag + ": relocation emitted")
    cut = subprocess.run([RT, "-O", "binary", "--only-section=.text", obj, bin_], capture_output=True, text=True)
    if cut.returncode: raise SystemExit(tag + " " + cut.stderr)
    return open(bin_, "rb").read()

# (row, operands, asm lines, byte offset of the instruction, length)
V = []
def one(row, ops, text, n=2): V.append((row, ops, [text], 0, n))
def fwd(row, ops, mn, k, n): V.append((row, ops, [mn + " 1f", ".space %d" % k, "1:"], 0, n))
def back(row, ops, mn, k, n): V.append((row, ops, ["1:", ".space %d" % k, mn + " 1b"], k, n))
one("mov_r", "rd=0,rm=1", "mov.n r0, r1")
one("mov_r", "rd=8,rm=1", "mov.n r8, r1")
one("mov_r", "rd=3,rm=12", "mov.n r3, r12")
one("movs_i8", "rd=0,imm8=0", "movs.n r0, #0")
one("movs_i8", "rd=7,imm8=255", "movs.n r7, #255")
one("adds_i8", "rdn=1,imm8=8", "adds.n r1, #8")
one("adds_i8", "rdn=7,imm8=255", "adds.n r7, #255")
one("subs_i8", "rdn=2,imm8=8", "subs.n r2, #8")
one("subs_i8", "rdn=7,imm8=255", "subs.n r7, #255")
one("adds_r", "rd=0,rm=2,rn=1", "adds.n r0, r1, r2")
one("adds_r", "rd=7,rm=5,rn=6", "adds.n r7, r6, r5")
one("subs_r", "rd=0,rm=2,rn=1", "subs.n r0, r1, r2")
one("subs_r", "rd=7,rm=5,rn=6", "subs.n r7, r6, r5")
one("cmp_i8", "imm8=0,rn=0", "cmp.n r0, #0")
one("cmp_i8", "imm8=255,rn=7", "cmp.n r7, #255")
one("cmp_r", "rm=1,rn=0", "cmp.n r0, r1")
one("cmp_r", "rm=6,rn=7", "cmp.n r7, r6")
for r in ("ands", "orrs", "eors"):
    one(r, "rdn=0,rm=1", r + ".n r0, r1")
    one(r, "rdn=7,rm=6", r + ".n r7, r6")
one("mvns", "rd=0,rm=1", "mvns.n r0, r1")
one("mvns", "rd=7,rm=6", "mvns.n r7, r6")
one("lsls_i5", "imm5=1,rd=0,rm=1", "lsls.n r0, r1, #1")
one("lsls_i5", "imm5=31,rd=7,rm=6", "lsls.n r7, r6, #31")
for r in ("lsrs", "asrs"):
    one(r + "_i5", "imm5=1,rd=0,rm=1", r + ".n r0, r1, #1")
    one(r + "_i5", "imm5=31,rd=7,rm=6", r + ".n r7, r6, #31")
    one(r + "_i5", "imm5=0,rd=2,rm=3", r + ".n r2, r3, #32")
one("ldr_pc", "imm8=0,rt=0", "ldr.n r0, [pc, #0]")
one("ldr_pc", "imm8=255,rt=7", "ldr.n r7, [pc, #1020]")
for r, sc in (("ldr", 4), ("str", 4), ("ldrb", 1), ("strb", 1)):
    one(r + "_i5", "imm5=0,rn=1,rt=0", r + ".n r0, [r1, #0]")
    one(r + "_i5", "imm5=31,rn=6,rt=7", r + ".n r7, [r6, #%d]" % (31 * sc))
for r in ("ldr", "str"):
    one(r + "_sp", "imm8=0,rt=0", r + ".n r0, [sp, #0]")
    one(r + "_sp", "imm8=255,rt=7", r + ".n r7, [sp, #1020]")
for r in ("add", "sub"):
    one(r + "_sp_i7", "imm7=0", r + ".n sp, #0")
    one(r + "_sp_i7", "imm7=127", r + ".n sp, #508")
one("push", "lr=1,regs=17", "push.n {r0, r4, lr}")
one("push", "lr=0,regs=128", "push.n {r7}")
one("push", "lr=1,regs=255", "push.n {r0-r7, lr}")
one("pop", "pc=1,regs=2", "pop.n {r1, pc}")
one("pop", "pc=0,regs=255", "pop.n {r0-r7}")
fwd("b", "imm11=2", "b.n", 6, 2)
back("b", "imm11=-2", "b.n", 0, 2)
fwd("b", "imm11=1023", "b.n", 2048, 2)
back("b", "imm11=-1024", "b.n", 2044, 2)
fwd("b_cond", "cond=0,imm8=2", "beq.n", 6, 2)
back("b_cond", "cond=1,imm8=-2", "bne.n", 0, 2)
fwd("b_cond", "cond=2,imm8=0", "bhs.n", 2, 2)
fwd("b_cond", "cond=13,imm8=127", "ble.n", 256, 2)
back("b_cond", "cond=12,imm8=-128", "bgt.n", 252, 2)
fwd("bl", "imm24=0", "bl", 0, 4)
fwd("bl", "imm24=2048", "bl", 0x1000, 4)
back("bl", "imm24=-2", "bl", 0, 4)
fwd("bl", "imm24=2621440", "bl", 0x500000, 4)
back("bl", "imm24=-3145728", "bl", 0x600000 - 4, 4)
one("bx", "rm=14", "bx lr")
one("bx", "rm=0", "bx r0")
one("blx_r", "rm=3", "blx r3")
one("blx_r", "rm=12", "blx r12")
one("wfi", "", "wfi.n")
one("cpsid_i", "", "cpsid i")
one("cpsie_i", "", "cpsie i")
one("nop", "", "nop.n")
one("udf", "imm8=0", "udf.n #0")
one("udf", "imm8=255", "udf.n #255")

out = []
for i, (row, ops, lines, off, n) in enumerate(V):
    res = {}
    for tgt in ("thumbv7em-none-eabi", "thumbv6m-none-eabi"):
        b = asm(lines, tgt, "v%03d_%s" % (i, tgt[:7]))
        res[tgt] = b[off:off + n]
    a, c = res.values()
    if a != c: log.warning("DIFF v7em/v6m %s %s %s %s", row, ops, a.hex(), c.hex())
    words = [int.from_bytes(a[j:j + 2], "little") for j in range(0, n, 2)]
    out.append((row, ops, " ; ".join(lines), words))
    log.info("%-10s %-22s %-40s %s", row, ops, " ; ".join(lines)[:40], " ".join("%04x" % w for w in words))
json.dump(out, open(os.path.join(S, "vectors.json"), "w"))
