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
import logging
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

log = logging.getLogger(__name__)

GIT_ID = ["-c", "user.name=slice", "-c", "user.email=slice@conformance.invalid"]
VERBS = {
    "check": ["check"],
    "test": ["test", "--level", "sim", "firmware"],
    "accept": ["test", "--accept", "current_step.settle"],
    "identify": ["identify", "cuprite:esc_a.drive_a", "--from",
                 "fixtures/bench/s1.lart", "fixtures/bench/s2.lart", "fixtures/bench/s3.lart"],
}
MACHINES = {"amd64": "x86_64", "arm64": "aarch64"}
SYSTEMS = {"darwin": "macos"}


class PrepError(Exception):
    """A step that cannot complete; the case's build fails."""


def lithos_exe(env):
    """The `lithos` under test: `LITHOS`, else the one on `PATH`."""
    return env.get("LITHOS") or shutil.which("lithos") or "lithos"


def host_key():
    """The manifest key of this host (`x86_64-linux`, `aarch64-macos`)."""
    machine = platform.machine().lower()
    system = platform.system().lower()
    return f"{MACHINES.get(machine, machine)}-{SYSTEMS.get(system, system)}"


def run(argv, cwd="."):
    """Run one command, log its output, return its exit code."""
    done = subprocess.run(argv, cwd=cwd, capture_output=True, text=True, check=False)
    log.info("%s -> %d", " ".join(argv), done.returncode)
    log.debug("%s%s", done.stdout, done.stderr)
    return done.returncode


def run_checked(argv, cwd="."):
    """Run one command; a nonzero exit is a `PrepError`."""
    code = run(argv, cwd)
    raise_if(None if code == 0 else f"{' '.join(argv)} exited {code}")


def raise_if(message):
    """Raise `PrepError(message)` unless `message` is None."""
    if message is not None:
        raise PrepError(message)


def build_hash(manifest_text, key):
    """The `build` hash a manifest written by `lithos init` gives for `key`, or None."""
    m = re.search(r'"%s"\s*=\s*"(sha256:[0-9a-f]{64})"' % re.escape(key), manifest_text)
    return m.group(1) if m else None


def install_hash(exe, key):
    """The `build` hash `lithos init` writes for the running install (10.1 init, 10.2 Toolchain)."""
    with tempfile.TemporaryDirectory() as tmp:
        run_checked(["git", "init", "-q", tmp])
        run_checked([exe, "init"], cwd=tmp)
        found = build_hash((Path(tmp) / "lithos.toml").read_text(encoding="utf-8"), key)
    raise_if(None if found else f"lithos init wrote no build hash for {key}")
    return found


def cc_hash():
    """sha256 of the `arm-none-eabi-gcc` on `PATH`."""
    cc = shutil.which("arm-none-eabi-gcc")
    raise_if(None if cc else "arm-none-eabi-gcc not on PATH")
    return "sha256:" + hashlib.sha256(Path(cc).read_bytes()).hexdigest()


def pinned_manifest(text, key, install, cc):
    """The manifest text with this host's two placeholders filled, and the fill count."""
    pin = re.escape(f'"{key}"')
    text, n1 = re.subn(pin + r' = "sha256:<install manifest hash>"', f'"{key}" = "{install}"', text)
    text, n2 = re.subn(pin + r' = "sha256:<cc hash>"', f'"{key}" = "{cc}"', text)
    return text, n1 + n2


def write_manifest(env):
    """Step `base`, part 1: write this host's hashes into `lithos.toml`."""
    key = host_key()
    manifest = Path("lithos.toml")
    text, filled = pinned_manifest(manifest.read_text(encoding="utf-8"), key,
                                   install_hash(lithos_exe(env), key), cc_hash())
    raise_if(None if filled == 2 else f"manifest has no placeholder pair for {key}")
    manifest.write_text(text, encoding="utf-8", newline="\n")


def check_steps(steps):
    """Refuse an unknown step or an empty list."""
    unknown = [s for s in steps if s != "base" and s not in VERBS]
    raise_if(f"unknown step {unknown[0]}" if unknown else None)
    raise_if(None if steps else "no step given")


def step_actions(step, exe, key):
    """The actions of one checked step, then its commit."""
    engine = [[exe, "update", "engine:feldspar-stats", "--release"]] * (key == "x86_64-linux")
    own = ([write_manifest, [exe, "init"], *engine] if step == "base"
           else [[exe, *VERBS.get(step, [])]])
    return own + [["git", *GIT_ID, "add", "-A"],
                  ["git", *GIT_ID, "commit", "-q", "--allow-empty", "-m", f"prep: {step}"]]


def plan(steps, exe, key):
    """The actions of `steps`, in order: callables taking the environment, or argv lists."""
    check_steps(steps)
    return [action for step in steps for action in step_actions(step, exe, key)]


def execute(actions, env):
    """Perform each action; the first failure raises."""
    for action in actions:
        _ = action(env) if callable(action) else run_checked(action)


def main(argv, env):
    """Plan and execute; the process exit code."""
    try:
        execute(plan(argv, lithos_exe(env), host_key()), env)
    except (PrepError, OSError) as exc:
        log.error("prep.py: %s", exc)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:], dict(os.environ)))
