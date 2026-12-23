#!/usr/bin/env python3
"""Cross compiles the UI crate into a static library for meson to link."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

source_root, build_root, cpu, cc, output = sys.argv[1:]
triple = f"{cpu}-linux-android"
target_dir = Path(build_root).resolve() / "cargo-target"
pkg_config_dir = str(Path(build_root).resolve() / "meson-uninstalled")

env = dict(
    os.environ,
    PKG_CONFIG_ALLOW_CROSS="1",
    # only ever use the cross compiled libraries, never the ones of the host
    PKG_CONFIG_LIBDIR=pkg_config_dir,
    PKG_CONFIG_PATH=pkg_config_dir,
    CARGO_PROFILE_RELEASE_LTO="off",
    CARGO_PROFILE_RELEASE_DEBUG="0",
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS="16",
)
env[f"CC_{triple.replace('-', '_')}"] = cc
env[f"CARGO_TARGET_{triple.upper().replace('-', '_')}_LINKER"] = cc

subprocess.run(
    [
        "cargo", "rustc", "--release", "--lib", "--crate-type", "staticlib",
        "--manifest-path", str(Path(source_root) / "Cargo.toml"),
        "--package", "rnote",
        "--target", triple,
        "--target-dir", str(target_dir),
    ],
    env=env,
    check=True,
)

built = target_dir / triple / "release" / "librnote.a"
# keep the timestamp, so that nothing is relinked if cargo did not rebuild
if not os.path.exists(output) or built.stat().st_mtime > os.path.getmtime(output):
    shutil.copy2(built, output)
