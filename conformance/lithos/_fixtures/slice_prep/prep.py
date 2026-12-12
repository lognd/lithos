"""Prepare a scratch copy of examples/bldc_esc for one slice case (lithos 14.5.6).

usage: python3 -I prep.py <step> [<step> ..]

Shared fixture of every case under conformance/lithos/slice_bldc/; the runner copies it into the
scratch workspace and runs it as the case's `build` (lithos 11.11) in the workspace root, which the
runner has made a git repository with one commit. Steps run in order; each is followed by a commit.

  base      write the manifest hashes of this host (14.5.2), run `lithos init`, and on x86_64-linux
            `lithos update engine:feldspar-stats --release`
  check     lithos check
  test      lithos test --level sim firmware
  accept    lithos test --accept current_step.settle
  identify  lithos identify cuprite:esc_a.drive_a --from fixtures/bench/s1.lart .. s3.lart

The environment is the case environment: `PATH` and `LITHOS` only. Any failing step exits 1.
"""
import hashlib
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

GIT_ID = ["-c", "user.name=slice", "-c", "user.email=slice@conformance.invalid"]
VERBS = {
    "check": ["check"],
    "test": ["test", "--level", "sim", "firmware"],
    "accept": ["test", "--accept", "current_step.settle"],
    "identify": ["identify", "cuprite:esc_a.drive_a", "--from",
                 "fixtures/bench/s1.lart", "fixtures/bench/s2.lart", "fixtures/bench/s3.lart"],
}


def fail(msg):
    sys.stderr.write(f"prep.py: {msg}\n")
    sys.exit(1)


def lithos():
    exe = os.environ.get("LITHOS") or shutil.which("lithos")
    if not exe:
        fail("no lithos: LITHOS unset and lithos not on PATH")
    return exe


def run(argv, cwd="."):
    r = subprocess.run(argv, cwd=cwd)
    if r.returncode != 0:
        fail(f"{' '.join(argv)} exited {r.returncode}")


def host_key():
    machine = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(),
                                                          platform.machine().lower())
    system = {"darwin": "macos"}.get(platform.system().lower(), platform.system().lower())
    return f"{machine}-{system}"


def install_hash():
    """The `build` hash `lithos init` writes for the running install (10.1 init, 10.2 Toolchain)."""
    with tempfile.TemporaryDirectory() as tmp:
        run(["git", "init", "-q", tmp])
        run([lithos(), "init"], cwd=tmp)
        text = (Path(tmp) / "lithos.toml").read_text(encoding="utf-8")
    m = re.search(r'"%s"\s*=\s*"(sha256:[0-9a-f]{64})"' % re.escape(host_key()), text)
    if not m:
        fail(f"lithos init wrote no build hash for {host_key()}")
    return m.group(1)


def cc_hash():
    cc = shutil.which("arm-none-eabi-gcc")
    if not cc:
        fail("arm-none-eabi-gcc not on PATH")
    return "sha256:" + hashlib.sha256(Path(cc).read_bytes()).hexdigest()


def base():
    key = host_key()
    manifest = Path("lithos.toml")
    text = manifest.read_text(encoding="utf-8")
    pin = re.escape(f'"{key}"')
    text, n1 = re.subn(pin + r' = "sha256:<install manifest hash>"', f'"{key}" = "{install_hash()}"', text)
    text, n2 = re.subn(pin + r' = "sha256:<cc hash>"', f'"{key}" = "{cc_hash()}"', text)
    if n1 != 1 or n2 != 1:
        fail(f"manifest has no placeholder pair for {key}")
    manifest.write_text(text, encoding="utf-8", newline="\n")
    run([lithos(), "init"])
    if key == "x86_64-linux":
        run([lithos(), "update", "engine:feldspar-stats", "--release"])


def commit(step):
    run(["git", *GIT_ID, "add", "-A"])
    run(["git", *GIT_ID, "commit", "-q", "--allow-empty", "-m", f"prep: {step}"])


def main(steps):
    if not steps:
        fail("no step given")
    for step in steps:
        if step == "base":
            base()
        elif step in VERBS:
            run([lithos(), *VERBS[step]])
        else:
            fail(f"unknown step {step}")
        commit(step)


if __name__ == "__main__":
    main(sys.argv[1:])
