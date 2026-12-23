#!/usr/bin/env python3
"""Adds the permissions pixiewood has no option for to the generated manifest."""

import sys
from pathlib import Path

PERMISSIONS = ["android.permission.MANAGE_EXTERNAL_STORAGE"]

manifest = Path(sys.argv[1]) / ".pixiewood/android/app/src/main/AndroidManifest.xml"
if manifest.exists():
    content = manifest.read_text()
    missing = "".join(
        f'<uses-permission android:name="{p}"/>\n  ' for p in PERMISSIONS if p not in content
    )
    if missing:
        manifest.write_text(content.replace("<application", missing + "<application", 1))
