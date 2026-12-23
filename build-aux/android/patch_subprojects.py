#!/usr/bin/env python3
"""Applies the patches in `patches/` to the subprojects, once.

The file name up to the first dash is the name of the subproject. No two patches
may change the same file, so that each can be checked and updated on its own.
"""

import fcntl
import subprocess
import sys
from pathlib import Path

source_root = Path(sys.argv[1])

# the architectures are configured in parallel and share the subprojects,
# the lock is held until the script exits
lock = open(__file__)
fcntl.flock(lock, fcntl.LOCK_EX)

for patch in sorted((Path(__file__).parent / "patches").glob("*.patch")):
    subproject = source_root / "subprojects" / patch.name.split("-")[0]
    apply = ["git", "-C", str(subproject), "apply"]
    # applies in reverse only if it is already applied
    check = subprocess.run(apply + ["--reverse", "--check", str(patch)], capture_output=True)
    if check.returncode != 0:
        # start over from the unpatched files, an older version of the patch may be applied
        numstat = subprocess.run(apply + ["--numstat", str(patch)], capture_output=True, text=True, check=True)
        files = [line.split("\t")[2] for line in numstat.stdout.splitlines()]
        subprocess.run(["git", "-C", str(subproject), "checkout", "--quiet", "--"] + files, check=True)
        subprocess.run(apply + [str(patch)], check=True)
