#!/usr/bin/env python3
"""Copies the generated `config.rs` into the source tree.

The architectures are configured in parallel and share the source tree, so the
file has to be replaced in one step.
"""

import os
import shutil
import sys

source, destination = sys.argv[1:]
temporary = f"{destination}.{os.getpid()}.tmp"
shutil.copyfile(source, temporary)
os.replace(temporary, destination)
