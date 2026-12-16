#!/usr/bin/env python3
"""
Automated design verification harness for gpui-glass.
Pure Python 3 stdlib only (no Pillow/PIL/numpy).
"""

from __future__ import annotations

import argparse
import ast
import datetime as dt
import glob
import hashlib
import json
import math
import os
import platform
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[1]
AUDIT_DIR = REPO_ROOT / ".agents" / "audit"
CAPTURES_DIR = AUDIT_DIR / "captures"
BASELINES_DIR = REPO_ROOT / "docs" / "screenshots" / "baselines"
REPORT_PATH = AUDIT_DIR / "verification-report.json"
REVIEW_PATH = AUDIT_DIR / "independent-review.json"
ATTESTATION_PATH = AUDIT_DIR / "gpu-attestation.json"
BASELINE_MANIFEST_PATH = BASELINES_DIR / "manifest.json"

REQUIRED_EVALUATOR_ROLES = (
    "visual-design-critic",
    "geometry-reviewer",
    "interaction-reviewer",
    "gpu-rendering-verifier",
    "accessibility-auditor",
)

CAPTURE_VIEWS: list[tuple[str, list[str]]] = [
    ("catalog-structural-light", ["--tab", "catalog-structural"]),
    ("catalog-structural-dark", ["--tab", "catalog-structural", "--dark"]),
    ("catalog-glass-light", ["--tab", "catalog-glass"]),
    ("catalog-glass-dark", ["--tab", "catalog-glass", "--dark"]),
    ("catalog-inputs-light", ["--tab", "catalog-inputs"]),
    ("catalog-inputs-dark", ["--tab", "catalog-inputs", "--dark"]),
    ("geometry-light", ["--tab", "geometry"]),
    ("geometry-dark", ["--tab", "geometry", "--dark"]),
    ("liquid-glass-popover-light", ["--tab", "liquid-glass", "--popover"]),
    ("liquid-glass-popover-dark", ["--tab", "liquid-glass", "--popover", "--dark"]),
]

EXPECTED_UI_COMPONENTS = {
    "structural": [
        "Avatar",
        "CapsuleButton",
        "CircularButton",
        "ConcentricContainer",
        "ContinuousCard",
        "FormSection",
        "GroupedInlineInput",
        "InsetGroupedList",
        "MultilineInput",
        "NavigationHeader",
        "ScrollContainer",
        "SearchField",
        "SecureInput",
        "SettingsRow",
        "SettingsSection",
        "StandaloneInput",
        "TextInput",
        "TextInputState",
    ],
    "glass": [
        "GlassButton",
        "GlassIconButton",
        "Popover",
        "SegmentedControl",
        "Slider",
        "TabBar",
        "Toggle",
        "Toolbar",
    ],
}

MAX_DIFF_PERCENT = 1.0
MAX_MEAN_ABS_ERROR = 2.0
CHANNEL_DIFF_TOLERANCE = 2

FINGERPRINT_EXCLUDED_DIRS = {"target", ".git", "__pycache__", ".pytest_cache", "node_modules"}
FINGERPRINT_EXCLUDED_FILES = {".DS_Store"}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            chunk = f.read(65536)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def current_git_commit(root: Path = REPO_ROOT) -> str:
    res = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode == 0:
        return res.stdout.strip()
    return "UNKNOWN"


def compute_source_tree_fingerprint(root: Path = REPO_ROOT) -> str:
    """
    Deterministic SHA-256 over:
    crates/, apps/, examples/, scripts/, .agents/rules/, .agents/skills/,
    .agents/agents/, .agents/hooks*, docs/screenshots/baselines/
    """
    targets: list[Path] = [
        root / "crates",
        root / "apps",
        root / "examples",
        root / "scripts",
        root / ".agents" / "rules",
        root / ".agents" / "skills",
        root / ".agents" / "agents",
        root / "docs" / "screenshots" / "baselines",
    ]
    agents_dir = root / ".agents"
    if agents_dir.is_dir():
        for entry in sorted(agents_dir.iterdir(), key=lambda p: p.name):
            if entry.name.startswith("hooks"):
                targets.append(entry)

    files: list[Path] = []
    seen: set[Path] = set()
    for target in targets:
        if not target.exists():
            continue
        if target.is_file():
            resolved = target.resolve()
            if resolved not in seen:
                seen.add(resolved)
                files.append(target)
        elif target.is_dir():
            for dirpath, dirnames, filenames in os.walk(target):
                dirnames[:] = sorted(
                    d for d in dirnames if d not in FINGERPRINT_EXCLUDED_DIRS
                )
                for fn in sorted(filenames):
                    if fn in FINGERPRINT_EXCLUDED_FILES or fn.endswith((".pyc", ".pyo")):
                        continue
                    fp = Path(dirpath) / fn
                    resolved = fp.resolve()
                    if resolved not in seen:
                        seen.add(resolved)
                        files.append(fp)

    rel_sorted = sorted(files, key=lambda p: p.relative_to(root).as_posix())
    h = hashlib.sha256()
    for fp in rel_sorted:
        rel = fp.relative_to(root).as_posix().encode("utf-8")
        h.update(rel)
        h.update(b"\x00")
        with fp.open("rb") as f:
            while True:
                chunk = f.read(65536)
                if not chunk:
                    break
                h.update(chunk)
        h.update(b"\x00")
    return h.hexdigest()


# ---------------------------------------------------------------------------
# Pure Python stdlib PNG decoder & encoder (8-bit RGB/RGBA/Gray, filters 0-4)
# ---------------------------------------------------------------------------

PNG_SIG = b"\x89PNG\r\n\x1a\n"


def decode_png_rgba(path: Path) -> tuple[int, int, bytes]:
    data = path.read_bytes()
    if len(data) < 8 or data[:8] != PNG_SIG:
        raise ValueError(f"Not a valid PNG signature: {path}")

    pos = 8
    width = height = bit_depth = color_type = interlace = 0
    saw_ihdr = False
    idat_chunks: list[bytes] = []

    while pos + 8 <= len(data):
        length, chunk_type = struct.unpack(">I4s", data[pos : pos + 8])
        chunk_start = pos + 8
        chunk_end = chunk_start + length
        if chunk_end + 4 > len(data):
            raise ValueError(f"Truncated PNG chunk in {path}")
        chunk_data = data[chunk_start:chunk_end]
        pos = chunk_end + 4  # skip 4-byte CRC

        if chunk_type == b"IHDR":
            if len(chunk_data) != 13:
                raise ValueError(f"Invalid IHDR length in {path}")
            width, height, bit_depth, color_type, comp, flt, interlace = struct.unpack(
                ">IIBBBBB", chunk_data
            )
            if comp != 0 or flt != 0:
                raise ValueError(f"Unsupported PNG compression/filter method in {path}")
            if interlace != 0:
                raise ValueError(f"Interlaced PNG not supported: {path}")
            if bit_depth != 8:
                raise ValueError(f"Only 8-bit PNG supported (got {bit_depth}): {path}")
            if color_type not in (0, 2, 4, 6):
                raise ValueError(f"Unsupported PNG color type {color_type} in {path}")
            saw_ihdr = True
        elif chunk_type == b"IDAT":
            idat_chunks.append(chunk_data)
        elif chunk_type == b"IEND":
            break

    if not saw_ihdr or width <= 0 or height <= 0:
        raise ValueError(f"Missing or invalid IHDR in {path}")

    channels_map = {0: 1, 2: 3, 4: 2, 6: 4}
    bpp = channels_map[color_type]
    stride = width * bpp
    raw = zlib.decompress(b"".join(idat_chunks))
    expected_len = height * (stride + 1)
    if len(raw) != expected_len:
        raise ValueError(
            f"Decompressed PNG size mismatch in {path}: got {len(raw)}, expected {expected_len}"
        )

    unfiltered = bytearray(height * stride)
    mv_raw = memoryview(raw)
    prev = bytes(stride)
    row_len = stride + 1

    for y in range(height):
        rs = y * row_len
        ftype = raw[rs]
        src = mv_raw[rs + 1 : rs + row_len]
        dst = bytearray(stride)

        if ftype == 0:  # None
            dst[:] = src
        elif ftype == 1:  # Sub
            for i in range(bpp):
                dst[i] = src[i]
            for i in range(bpp, stride):
                dst[i] = (src[i] + dst[i - bpp]) & 0xFF
        elif ftype == 2:  # Up
            for i in range(stride):
                dst[i] = (src[i] + prev[i]) & 0xFF
        elif ftype == 3:  # Average
            for i in range(bpp):
                dst[i] = (src[i] + (prev[i] >> 1)) & 0xFF
            for i in range(bpp, stride):
                dst[i] = (src[i] + ((dst[i - bpp] + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:  # Paeth
            for i in range(bpp):
                dst[i] = (src[i] + prev[i]) & 0xFF
            for i in range(bpp, stride):
                a = dst[i - bpp]
                b = prev[i]
                c = prev[i - bpp]
                p = a + b - c
                pa = p - a if p >= a else a - p
                pb = p - b if p >= b else b - p
                pc = p - c if p >= c else c - p
                if pa <= pb and pa <= pc:
                    pr = a
                elif pb <= pc:
                    pr = b
                else:
                    pr = c
                dst[i] = (src[i] + pr) & 0xFF
        else:
            raise ValueError(f"Invalid PNG filter type {ftype} at row {y} in {path}")

        unfiltered[y * stride : (y + 1) * stride] = dst
        prev = dst

    if color_type == 6:
        return width, height, bytes(unfiltered)

    rgba = bytearray(width * height * 4)
    if color_type == 2:
        rgba[0::4] = unfiltered[0::3]
        rgba[1::4] = unfiltered[1::3]
        rgba[2::4] = unfiltered[2::3]
        rgba[3::4] = b"\xff" * (width * height)
    elif color_type == 0:
        rgba[0::4] = unfiltered
        rgba[1::4] = unfiltered
        rgba[2::4] = unfiltered
        rgba[3::4] = b"\xff" * (width * height)
    elif color_type == 4:
        g = unfiltered[0::2]
        a = unfiltered[1::2]
        rgba[0::4] = g
        rgba[1::4] = g
        rgba[2::4] = g
        rgba[3::4] = a
    return width, height, bytes(rgba)


def _png_chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag)
    crc = zlib.crc32(payload, crc) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def encode_png_rgba(path: Path, width: int, height: int, rgba: bytes) -> None:
    stride = width * 4
    if len(rgba) != height * stride:
        raise ValueError("RGBA buffer size does not match width*height*4")
    raw_rows = bytearray(height * (stride + 1))
    mv = memoryview(rgba)
    for y in range(height):
        dst_off = y * (stride + 1)
        raw_rows[dst_off] = 0  # Filter None
        raw_rows[dst_off + 1 : dst_off + 1 + stride] = mv[y * stride : (y + 1) * stride]
    compressed = zlib.compress(bytes(raw_rows), level=6)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png_bytes = (
        PNG_SIG
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", compressed)
        + _png_chunk(b"IEND", b"")
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png_bytes)


def check_non_blank(width: int, height: int, rgba: bytes) -> tuple[bool, dict[str, float]]:
    total_pixels = width * height
    if total_pixels == 0:
        return False, {"luma_stddev": 0.0, "channel_span": 0.0}

    # Subsample up to ~200k pixels cleanly across the full frame for fast variance check
    step_px = max(1, total_pixels // 200_000)
    step_bytes = step_px * 4
    r_slice = rgba[0::step_bytes]
    g_slice = rgba[1::step_bytes]
    b_slice = rgba[2::step_bytes]
    a_slice = rgba[3::step_bytes]

    n = len(r_slice)
    span_r = max(r_slice) - min(r_slice)
    span_g = max(g_slice) - min(g_slice)
    span_b = max(b_slice) - min(b_slice)
    max_span = float(max(span_r, span_g, span_b))
    max_alpha = max(a_slice)

    lumas = [0.2126 * r + 0.7152 * g + 0.0722 * b for r, g, b in zip(r_slice, g_slice, b_slice)]
    mean_l = sum(lumas) / n
    var_l = sum((l - mean_l) ** 2 for l in lumas) / n
    std_l = math.sqrt(var_l)

    non_blank = max_alpha > 0 and max_span >= 8.0 and std_l >= 1.0
    return non_blank, {"luma_stddev": round(std_l, 3), "channel_span": round(max_span, 1)}


def compare_rgba_images(
    width: int,
    height: int,
    actual_rgba: bytes,
    baseline_path: Path,
    diff_out_path: Path | None = None,
) -> dict[str, Any]:
    b_w, b_h, base_rgba = decode_png_rgba(baseline_path)
    if (b_w, b_h) != (width, height):
        return {
            "dimension_mismatch": True,
            "baseline_width": b_w,
            "baseline_height": b_h,
            "diff_percent": 100.0,
            "mean_abs_error": 255.0,
            "rmse": 255.0,
            "diff_path": None,
        }

    if actual_rgba == base_rgba:
        return {
            "dimension_mismatch": False,
            "baseline_width": b_w,
            "baseline_height": b_h,
            "diff_percent": 0.0,
            "mean_abs_error": 0.0,
            "rmse": 0.0,
            "diff_path": None,
        }

    total_pixels = width * height
    changed_pixels = 0
    sum_abs = 0
    sum_sq = 0
    diff_buf = bytearray(len(actual_rgba)) if diff_out_path is not None else None

    for i in range(0, len(actual_rgba), 4):
        dr = abs(actual_rgba[i] - base_rgba[i])
        dg = abs(actual_rgba[i + 1] - base_rgba[i + 1])
        db = abs(actual_rgba[i + 2] - base_rgba[i + 2])
        da = abs(actual_rgba[i + 3] - base_rgba[i + 3])
        sum_abs += dr + dg + db + da
        sum_sq += dr * dr + dg * dg + db * db + da * da
        max_d = max(dr, dg, db, da)
        if max_d > CHANNEL_DIFF_TOLERANCE:
            changed_pixels += 1
            if diff_buf is not None:
                diff_buf[i] = 255
                diff_buf[i + 1] = 48
                diff_buf[i + 2] = 64
                diff_buf[i + 3] = 255
        elif diff_buf is not None:
            # Dimmed background context in diff image
            diff_buf[i] = actual_rgba[i] // 4
            diff_buf[i + 1] = actual_rgba[i + 1] // 4
            diff_buf[i + 2] = actual_rgba[i + 2] // 4
            diff_buf[i + 3] = 255

    total_channels = total_pixels * 4
    mae = sum_abs / total_channels
    rmse = math.sqrt(sum_sq / total_channels)
    diff_pct = (changed_pixels / total_pixels) * 100.0

    saved_diff_path = None
    if diff_out_path is not None and diff_buf is not None and changed_pixels > 0:
        encode_png_rgba(diff_out_path, width, height, bytes(diff_buf))
        saved_diff_path = diff_out_path.relative_to(REPO_ROOT).as_posix()

    return {
        "dimension_mismatch": False,
        "baseline_width": b_w,
        "baseline_height": b_h,
        "diff_percent": round(diff_pct, 4),
        "mean_abs_error": round(mae, 4),
        "rmse": round(rmse, 4),
        "diff_path": saved_diff_path,
    }


# ---------------------------------------------------------------------------
# Static & Harness Checks
# ---------------------------------------------------------------------------

def run_cmd(
    cmd: list[str], cwd: Path = REPO_ROOT, timeout: int = 300
) -> tuple[int, str, str]:
    proc = subprocess.run(
        cmd,
        cwd=cwd,
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )
    return proc.returncode, proc.stdout, proc.stderr


def check_component_inventory() -> dict[str, Any]:
    lib_rs = REPO_ROOT / "crates" / "liquid-glass-ui" / "src" / "lib.rs"
    if not lib_rs.exists():
        return {"status": "FAIL", "error": "crates/liquid-glass-ui/src/lib.rs missing"}

    src = lib_rs.read_text(encoding="utf-8")
    exported: set[str] = set()
    for match in re.finditer(r"pub use\s+(?:[\w:]+::)?\{([^}]+)\};", src, re.DOTALL):
        for token in match.group(1).split(","):
            name = token.strip().split(" as ")[0].strip()
            if name:
                exported.add(name)
    for match in re.finditer(r"pub use\s+[\w:]+::(\w+);", src):
        exported.add(match.group(1).strip())

    missing_structural = [c for c in EXPECTED_UI_COMPONENTS["structural"] if c not in exported]
    missing_glass = [c for c in EXPECTED_UI_COMPONENTS["glass"] if c not in exported]
    ok = not missing_structural and not missing_glass
    return {
        "status": "PASS" if ok else "FAIL",
        "structural_expected": len(EXPECTED_UI_COMPONENTS["structural"]),
        "glass_expected": len(EXPECTED_UI_COMPONENTS["glass"]),
        "missing_structural": missing_structural,
        "missing_glass": missing_glass,
        "exported_symbols": sorted(exported),
    }


def check_cjk_font_usage() -> dict[str, Any]:
    comp_dir = REPO_ROOT / "crates" / "liquid-glass-ui" / "src" / "components"
    if not comp_dir.is_dir():
        return {"status": "FAIL", "error": "components directory missing"}

    missing: list[str] = []
    checked: list[str] = []
    for rs_file in sorted(comp_dir.glob("*.rs")):
        if rs_file.name == "mod.rs":
            continue
        checked.append(rs_file.name)
        text = rs_file.read_text(encoding="utf-8")
        if "default_cjk_font_family" not in text:
            missing.append(rs_file.name)

    return {
        "status": "PASS" if not missing else "FAIL",
        "checked_files": checked,
        "missing_cjk_font": missing,
    }


def check_corner_smoothing_consistency() -> dict[str, Any]:
    shape_rs = REPO_ROOT / "crates" / "liquid-glass-geometry" / "src" / "shape.rs"
    material_rs = REPO_ROOT / "crates" / "liquid-glass-engine" / "src" / "material.rs"
    errors: list[str] = []

    if not shape_rs.exists():
        errors.append("shape.rs missing")
    else:
        s_txt = shape_rs.read_text(encoding="utf-8")
        if not re.search(r"APPLE_CONTINUOUS:\s*f32\s*=\s*0\.65\b", s_txt):
            errors.append("CornerSmoothing::APPLE_CONTINUOUS != 0.65")
        if not re.search(r"SQUIRCLE:\s*f32\s*=\s*1\.0\b", s_txt):
            errors.append("CornerSmoothing::SQUIRCLE != 1.0")

    if not material_rs.exists():
        errors.append("material.rs missing")
    else:
        m_txt = material_rs.read_text(encoding="utf-8")
        matches = re.findall(r"corner_smoothing:\s*([0-9.]+)", m_txt)
        if len(matches) < 4 or any(float(v) != 0.65 for v in matches):
            errors.append(f"material.rs preset corner_smoothing values inconsistent: {matches}")

    return {"status": "PASS" if not errors else "FAIL", "errors": errors}


def check_geometry_isolation_static() -> dict[str, Any]:
    ui_toml = (REPO_ROOT / "crates" / "liquid-glass-ui" / "Cargo.toml").read_text(encoding="utf-8")
    facade_toml = (REPO_ROOT / "crates" / "gpui-glass" / "Cargo.toml").read_text(encoding="utf-8")
    ex_toml = (REPO_ROOT / "examples" / "profile-editor" / "Cargo.toml").read_text(encoding="utf-8")

    errors: list[str] = []
    if 'default = ["glass"]' not in ui_toml or 'glass = ["dep:liquid-glass-engine"]' not in ui_toml:
        errors.append("liquid-glass-ui Cargo.toml missing optional glass feature gate")
    if 'glass = ["dep:liquid-glass-engine"' not in facade_toml:
        errors.append("gpui-glass Cargo.toml missing optional glass feature gate")
    if "default-features = false" not in ex_toml:
        errors.append("examples/profile-editor/Cargo.toml must set default-features = false")

    return {"status": "PASS" if not errors else "FAIL", "errors": errors}


def check_harness_integrity() -> dict[str, Any]:
    errors: list[str] = []
    rule = REPO_ROOT / ".agents" / "rules" / "apple-design.md"
    if not rule.exists():
        errors.append("Missing .agents/rules/apple-design.md")
    else:
        sz = rule.stat().st_size
        if sz == 0 or sz >= 24000:
            errors.append(f".agents/rules/apple-design.md invalid size {sz} bytes (must be 1..23999)")

    skill = REPO_ROOT / ".agents" / "skills" / "design-audit" / "SKILL.md"
    if not skill.exists() or skill.stat().st_size == 0:
        errors.append("Missing or empty .agents/skills/design-audit/SKILL.md")

    workflow_py = REPO_ROOT / ".agents" / "skills" / "design-audit" / "scripts" / "design_audit_workflow.py"
    if not workflow_py.exists():
        errors.append("Missing .agents/skills/design-audit/scripts/design_audit_workflow.py")
    else:
        try:
            compile(
                workflow_py.read_text(encoding="utf-8"),
                str(workflow_py),
                "exec",
                ast.PyCF_ALLOW_TOP_LEVEL_AWAIT,
            )
        except SyntaxError as exc:
            errors.append(f"design_audit_workflow.py syntax error: {exc}")

    for role in ("apple-design-researcher",) + REQUIRED_EVALUATOR_ROLES:
        agent_path = REPO_ROOT / ".agents" / "agents" / f"{role}.md"
        if not agent_path.exists():
            errors.append(f"Missing .agents/agents/{role}.md")
            continue
        txt = agent_path.read_text(encoding="utf-8")
        fm_match = re.match(r"^---\s*\n(.*?)\n---", txt, re.DOTALL)
        if not fm_match:
            errors.append(f"{role}.md missing YAML frontmatter")
            continue
        fm = fm_match.group(1)
        tools_match = re.search(r"tools:\s*\[([^\]]*)\]", fm)
        if tools_match:
            tools_str = tools_match.group(1)
            if "write_file" in tools_str or "edit_file" in tools_str:
                errors.append(f"{role}.md must NOT grant write_file or edit_file")

    hooks_json = REPO_ROOT / ".agents" / "hooks.json"
    if not hooks_json.exists():
        errors.append("Missing .agents/hooks.json")
    else:
        try:
            hj = json.loads(hooks_json.read_text(encoding="utf-8"))
            for key in ("design-quality-gate", "anti-tamper-guard"):
                if key not in hj:
                    errors.append(f"hooks.json missing {key}")
                elif hj[key].get("enabled") is False:
                    errors.append(f"hooks.json has {key} disabled")
        except json.JSONDecodeError as exc:
            errors.append(f"hooks.json invalid JSON: {exc}")

    for test_rel in (
        "crates/liquid-glass-ui/tests/design_system_audit.rs",
        "crates/liquid-glass-engine/tests/glass_design_audit.rs",
    ):
        tp = REPO_ROOT / test_rel
        if not tp.exists():
            errors.append(f"Missing {test_rel}")
        elif "#[ignore" in tp.read_text(encoding="utf-8"):
            errors.append(f"{test_rel} contains forbidden #[ignore]")

    return {"status": "PASS" if not errors else "FAIL", "errors": errors}


def run_static_checks() -> dict[str, Any]:
    return {
        "component_inventory": check_component_inventory(),
        "cjk_font": check_cjk_font_usage(),
        "corner_smoothing": check_corner_smoothing_consistency(),
        "geometry_isolation_static": check_geometry_isolation_static(),
        "harness_integrity": check_harness_integrity(),
    }


def run_cargo_checks() -> dict[str, Any]:
    results: dict[str, Any] = {}
    commands: list[tuple[str, list[str]]] = [
        (
            "gpui_glass_geometry_only_check",
            [
                "cargo",
                "check",
                "-p",
                "gpui-glass",
                "--no-default-features",
                "--features",
                "ui,platform",
            ],
        ),
        (
            "liquid_glass_ui_no_default_tests",
            ["cargo", "test", "-p", "liquid-glass-ui", "--no-default-features"],
        ),
        ("workspace_tests", ["cargo", "test", "--workspace"]),
        (
            "profile_editor_check",
            [
                "cargo",
                "check",
                "--manifest-path",
                "examples/profile-editor/Cargo.toml",
            ],
        ),
    ]

    for key, cmd in commands:
        rc, out, err = run_cmd(cmd, timeout=600)
        combined = (out + "\n" + err).strip()
        tail = "\n".join(combined.splitlines()[-40:])
        results[key] = {
            "status": "PASS" if rc == 0 else "FAIL",
            "returncode": rc,
            "command": " ".join(cmd),
            "output_tail": tail,
        }

    # Zero liquid-glass-engine leak check across geometry-only targets
    leak_cmds = [
        [
            "cargo",
            "tree",
            "-p",
            "gpui-glass",
            "--no-default-features",
            "--features",
            "ui,platform",
            "-e",
            "normal",
        ],
        [
            "cargo",
            "tree",
            "--manifest-path",
            "examples/profile-editor/Cargo.toml",
            "-e",
            "normal",
        ],
    ]
    leak_found: list[str] = []
    leak_rc_ok = True
    for cmd in leak_cmds:
        rc, out, err = run_cmd(cmd, timeout=120)
        if rc != 0:
            leak_rc_ok = False
            leak_found.append(f"command failed ({rc}): {' '.join(cmd)}: {err.strip()}")
        elif "liquid-glass-engine" in out:
            leak_rc_ok = False
            leak_found.append(f"liquid-glass-engine leaked in: {' '.join(cmd)}")

    results["zero_engine_leak_check"] = {
        "status": "PASS" if leak_rc_ok and not leak_found else "FAIL",
        "leaks": leak_found,
    }
    return results


# ---------------------------------------------------------------------------
# Metal GPU Capture & Baseline Comparison
# ---------------------------------------------------------------------------

def probe_metal_gpu() -> dict[str, Any]:
    if platform.system() != "Darwin":
        return {"available": False, "reason": f"Non-macOS platform: {platform.system()}"}
    rc, out, err = run_cmd(["system_profiler", "SPDisplaysDataType"], timeout=30)
    if rc != 0:
        return {"available": False, "reason": f"system_profiler failed: {err.strip()}"}
    has_metal = "Metal" in out
    gpu_line = ""
    for line in out.splitlines():
        if "Chipset Model:" in line or "Metal" in line:
            gpu_line = (gpu_line + " | " + line.strip()).strip(" |")
    return {
        "available": has_metal,
        "detail": gpu_line or "No Metal display reported",
    }


def capture_view(view_name: str, extra_args: list[str], out_png: Path) -> tuple[bool, str]:
    out_png.parent.mkdir(parents=True, exist_ok=True)
    if out_png.exists():
        out_png.unlink()
    cmd = [
        "cargo",
        "run",
        "-p",
        "liquid-glass-gallery",
        "--features",
        "capture",
        "--",
        *extra_args,
        "--dump-png",
        str(out_png),
    ]
    rc, out, err = run_cmd(cmd, timeout=180)
    if rc != 0 or not out_png.exists():
        msg = (err or out).strip()
        tail = "\n".join(msg.splitlines()[-15:])
        return False, f"capture rc={rc}: {tail}"
    return True, "ok"


def run_gpu_captures_and_diffs(
    compare_baselines: bool = True,
) -> tuple[bool, str, list[dict[str, Any]]]:
    # Pre-build gallery capture target once so per-view invocations are fast
    build_rc, build_out, build_err = run_cmd(
        ["cargo", "build", "-p", "liquid-glass-gallery", "--features", "capture"],
        timeout=600,
    )
    if build_rc != 0:
        tail = "\n".join((build_out + "\n" + build_err).splitlines()[-30:])
        return False, f"CAPTURE_BUILD_FAILED: {tail}", []

    CAPTURES_DIR.mkdir(parents=True, exist_ok=True)
    captures: list[dict[str, Any]] = []
    all_ok = True

    for view_name, args in CAPTURE_VIEWS:
        png_path = CAPTURES_DIR / f"{view_name}.png"
        ok, msg = capture_view(view_name, args, png_path)
        if not ok:
            all_ok = False
            captures.append(
                {
                    "view": view_name,
                    "path": png_path.relative_to(REPO_ROOT).as_posix(),
                    "sha256": None,
                    "width": 0,
                    "height": 0,
                    "non_blank": False,
                    "diff_percent": None,
                    "mean_abs_error": None,
                    "baseline_sha256": None,
                    "status": "CAPTURE_FAILED",
                    "error": msg,
                }
            )
            continue

        try:
            w, h, rgba = decode_png_rgba(png_path)
        except Exception as exc:
            all_ok = False
            captures.append(
                {
                    "view": view_name,
                    "path": png_path.relative_to(REPO_ROOT).as_posix(),
                    "sha256": sha256_file(png_path),
                    "width": 0,
                    "height": 0,
                    "non_blank": False,
                    "diff_percent": None,
                    "mean_abs_error": None,
                    "baseline_sha256": None,
                    "status": "DECODE_FAILED",
                    "error": str(exc),
                }
            )
            continue

        non_blank, stats = check_non_blank(w, h, rgba)
        cap_sha = sha256_file(png_path)
        entry: dict[str, Any] = {
            "view": view_name,
            "path": png_path.relative_to(REPO_ROOT).as_posix(),
            "sha256": cap_sha,
            "width": w,
            "height": h,
            "non_blank": non_blank,
            "image_stats": stats,
            "diff_percent": None,
            "mean_abs_error": None,
            "rmse": None,
            "baseline_sha256": None,
            "diff_path": None,
            "status": "PASS" if non_blank else "BLANK_FRAME",
        }
        if not non_blank:
            all_ok = False

        if compare_baselines:
            baseline_png = BASELINES_DIR / f"{view_name}.png"
            if not baseline_png.exists():
                entry["status"] = "MISSING_BASELINE"
                all_ok = False
            else:
                entry["baseline_sha256"] = sha256_file(baseline_png)
                diff_out = CAPTURES_DIR / f"{view_name}.diff.png"
                if diff_out.exists():
                    diff_out.unlink()
                diff_res = compare_rgba_images(w, h, rgba, baseline_png, diff_out)
                entry["diff_percent"] = diff_res["diff_percent"]
                entry["mean_abs_error"] = diff_res["mean_abs_error"]
                entry["rmse"] = diff_res["rmse"]
                entry["diff_path"] = diff_res["diff_path"]
                if (
                    diff_res["dimension_mismatch"]
                    or diff_res["diff_percent"] > MAX_DIFF_PERCENT
                    or diff_res["mean_abs_error"] > MAX_MEAN_ABS_ERROR
                ):
                    entry["status"] = "BASELINE_DIFF_EXCEEDED"
                    all_ok = False

        captures.append(entry)

    status_str = "LIVE_GPU_VERIFIED" if all_ok else "CAPTURE_OR_DIFF_FAILED"
    return all_ok, status_str, captures


# ---------------------------------------------------------------------------
# Independent Review & Attestation Validation
# ---------------------------------------------------------------------------

def validate_independent_review(
    expected_git_commit: str,
    expected_fingerprint: str,
    expected_report_sha256: str | None = None,
) -> tuple[bool, list[str]]:
    if not REVIEW_PATH.exists():
        return False, ["Missing .agents/audit/independent-review.json"]
    try:
        review = json.loads(REVIEW_PATH.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return False, [f"Invalid JSON in independent-review.json: {exc}"]

    errors: list[str] = []
    if review.get("git_commit") != expected_git_commit:
        errors.append("independent-review.json git_commit mismatch")
    if review.get("source_tree_fingerprint") != expected_fingerprint:
        errors.append("independent-review.json source_tree_fingerprint mismatch")
    if expected_report_sha256 and review.get("verification_report_sha256") != expected_report_sha256:
        errors.append("independent-review.json verification_report_sha256 mismatch")
    if review.get("reviewer_separated_from_implementer") is not True:
        errors.append("reviewer_separated_from_implementer must be true")
    if review.get("overall_verdict") != "PASS":
        errors.append(f"independent-review.json overall_verdict={review.get('overall_verdict')} != PASS")

    roles_obj = review.get("roles", {})
    if isinstance(roles_obj, list):
        role_map = {r.get("role"): r for r in roles_obj if isinstance(r, dict)}
    elif isinstance(roles_obj, dict):
        role_map = roles_obj
    else:
        role_map = {}

    for role in REQUIRED_EVALUATOR_ROLES:
        r_entry = role_map.get(role)
        if not isinstance(r_entry, dict):
            errors.append(f"independent-review.json missing role {role}")
        elif r_entry.get("verdict") != "PASS":
            errors.append(f"independent-review.json role {role} verdict={r_entry.get('verdict')} != PASS")

    for finding in review.get("findings", []):
        if not isinstance(finding, dict):
            continue
        sev = str(finding.get("severity", "")).lower()
        status = str(finding.get("status", "unresolved")).lower()
        if sev in ("critical", "major") and status != "resolved":
            errors.append(
                f"Unresolved {sev} finding on {finding.get('component', 'unknown')}"
            )

    return len(errors) == 0, errors


def validate_gpu_attestation(
    expected_git_commit: str,
    expected_fingerprint: str,
) -> tuple[bool, list[str]]:
    if not ATTESTATION_PATH.exists():
        return False, ["Missing .agents/audit/gpu-attestation.json"]
    try:
        att = json.loads(ATTESTATION_PATH.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return False, [f"Invalid JSON in gpu-attestation.json: {exc}"]

    errors: list[str] = []
    if att.get("source_tree_fingerprint") != expected_fingerprint:
        errors.append("gpu-attestation.json source_tree_fingerprint mismatch")
    if att.get("git_commit") != expected_git_commit:
        errors.append("gpu-attestation.json git_commit mismatch")
    if not BASELINE_MANIFEST_PATH.exists():
        errors.append("Missing docs/screenshots/baselines/manifest.json")
    else:
        man_sha = sha256_file(BASELINE_MANIFEST_PATH)
        if att.get("baselines_manifest_sha256") != man_sha:
            errors.append("gpu-attestation.json baselines_manifest_sha256 mismatch")

    rev_ok, rev_errs = validate_independent_review(expected_git_commit, expected_fingerprint)
    if not rev_ok:
        errors.extend(rev_errs)
    elif REVIEW_PATH.exists() and att.get("independent_review_sha256") != sha256_file(REVIEW_PATH):
        errors.append("gpu-attestation.json independent_review_sha256 mismatch")

    return len(errors) == 0, errors


def write_report(report: dict[str, Any]) -> None:
    AUDIT_DIR.mkdir(parents=True, exist_ok=True)
    REPORT_PATH.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


# ---------------------------------------------------------------------------
# Subcommands
# ---------------------------------------------------------------------------

def cmd_mode_full() -> int:
    git_commit = current_git_commit()
    fp = compute_source_tree_fingerprint()
    static_checks = run_static_checks()
    cargo_checks = run_cargo_checks()
    gpu_probe = probe_metal_gpu()

    gpu_ok = False
    gpu_status = "UNVERIFIED_NO_GPU"
    captures: list[dict[str, Any]] = []
    if gpu_probe.get("available"):
        gpu_ok, gpu_status, captures = run_gpu_captures_and_diffs(compare_baselines=True)

    static_ok = all(v.get("status") == "PASS" for v in static_checks.values())
    cargo_ok = all(v.get("status") == "PASS" for v in cargo_checks.values())
    overall_ok = static_ok and cargo_ok and gpu_ok

    report = {
        "schema_version": 1,
        "mode": "full",
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS" if overall_ok else "FAIL",
        "gpu_verified": gpu_ok,
        "gpu_verification_status": gpu_status,
        "gpu_probe": gpu_probe,
        "checks": {
            "static": static_checks,
            "cargo": cargo_checks,
        },
        "captures": captures,
    }
    write_report(report)
    print(json.dumps({"overall_status": report["overall_status"], "gpu_verification_status": gpu_status, "report": str(REPORT_PATH)}, indent=2))
    return 0 if overall_ok else 1


def cmd_mode_static() -> int:
    git_commit = current_git_commit()
    fp = compute_source_tree_fingerprint()
    static_checks = run_static_checks()
    cargo_checks = run_cargo_checks()

    static_ok = all(v.get("status") == "PASS" for v in static_checks.values())
    cargo_ok = all(v.get("status") == "PASS" for v in cargo_checks.values())
    overall_ok = static_ok and cargo_ok

    report = {
        "schema_version": 1,
        "mode": "static",
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS" if overall_ok else "FAIL",
        "gpu_verified": False,
        "gpu_verification_status": "SKIPPED_STATIC_MODE",
        "checks": {
            "static": static_checks,
            "cargo": cargo_checks,
        },
        "captures": [],
    }
    write_report(report)
    print(json.dumps({"overall_status": report["overall_status"], "gpu_verification_status": "SKIPPED_STATIC_MODE", "report": str(REPORT_PATH)}, indent=2))
    return 0 if overall_ok else 1


def cmd_mode_ci_gpu_check() -> int:
    git_commit = current_git_commit()
    fp = compute_source_tree_fingerprint()
    gpu_probe = probe_metal_gpu()

    gpu_verified = False
    gpu_status = "UNVERIFIED_NO_GPU"
    captures: list[dict[str, Any]] = []
    attestation_errors: list[str] = []

    if gpu_probe.get("available"):
        with tempfile.TemporaryDirectory() as tmpdir:
            probe_png = Path(tmpdir) / "probe.png"
            ok, msg = capture_view("catalog-structural-light", ["--tab", "catalog-structural"], probe_png)
            if ok:
                gpu_verified, gpu_status, captures = run_gpu_captures_and_diffs(compare_baselines=True)
            else:
                gpu_probe["capture_probe_error"] = msg

    if not gpu_verified:
        att_ok, attestation_errors = validate_gpu_attestation(git_commit, fp)
        if att_ok:
            gpu_verified = True
            gpu_status = "ATTESTED_GPU_VERIFIED"
        else:
            gpu_verified = False
            gpu_status = "UNVERIFIED_NO_GPU"

    overall_ok = gpu_verified
    report = {
        "schema_version": 1,
        "mode": "ci-gpu-check",
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS" if overall_ok else "FAIL",
        "gpu_verified": gpu_verified,
        "gpu_verification_status": gpu_status,
        "gpu_probe": gpu_probe,
        "attestation_errors": attestation_errors,
        "checks": {},
        "captures": captures,
    }
    write_report(report)
    print(json.dumps({"overall_status": report["overall_status"], "gpu_verification_status": gpu_status, "attestation_errors": attestation_errors}, indent=2))
    return 0 if overall_ok else 2


def cmd_update_baselines(reason: str) -> int:
    if not reason or not reason.strip():
        print("ERROR: --update-baselines requires non-empty --reason", file=sys.stderr)
        return 1

    gpu_probe = probe_metal_gpu()
    if not gpu_probe.get("available"):
        print(f"ERROR: Metal GPU required for --update-baselines: {gpu_probe}", file=sys.stderr)
        return 1

    ok, status, captures = run_gpu_captures_and_diffs(compare_baselines=False)
    if not ok:
        print(f"ERROR: GPU capture failed during --update-baselines ({status})", file=sys.stderr)
        return 1

    BASELINES_DIR.mkdir(parents=True, exist_ok=True)
    manifest_entries: dict[str, Any] = {}
    for cap in captures:
        src = REPO_ROOT / cap["path"]
        dst = BASELINES_DIR / f"{cap['view']}.png"
        shutil.copy2(src, dst)
        manifest_entries[cap["view"]] = {
            "path": dst.relative_to(REPO_ROOT).as_posix(),
            "sha256": cap["sha256"],
            "width": cap["width"],
            "height": cap["height"],
        }

    manifest = {
        "schema_version": 1,
        "git_commit": current_git_commit(),
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "reason": reason.strip(),
        "baselines": manifest_entries,
    }
    BASELINE_MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Updated {len(manifest_entries)} baselines in {BASELINES_DIR}")
    return 0


def cmd_attest() -> int:
    git_commit = current_git_commit()
    fp = compute_source_tree_fingerprint()

    if not REPORT_PATH.exists():
        print("ERROR: Missing .agents/audit/verification-report.json; run --mode full first", file=sys.stderr)
        return 1

    report = json.loads(REPORT_PATH.read_text(encoding="utf-8"))
    if report.get("overall_status") != "PASS" or report.get("gpu_verified") is not True:
        print("ERROR: verification-report.json is not PASS with gpu_verified=true", file=sys.stderr)
        return 1
    if report.get("git_commit") != git_commit or report.get("source_tree_fingerprint") != fp:
        print("ERROR: verification-report.json is stale for current git_commit/source_tree_fingerprint", file=sys.stderr)
        return 1

    captures = report.get("captures", [])
    if len(captures) < len(CAPTURE_VIEWS):
        print("ERROR: verification-report.json missing full 10-view capture coverage", file=sys.stderr)
        return 1

    capture_hashes: dict[str, str] = {}
    for cap in captures:
        cp = REPO_ROOT / cap["path"]
        if not cp.exists() or sha256_file(cp) != cap.get("sha256") or not cap.get("non_blank"):
            print(f"ERROR: Capture invalid or missing on disk: {cap.get('path')}", file=sys.stderr)
            return 1
        capture_hashes[cap["view"]] = cap["sha256"]

    report_sha = sha256_file(REPORT_PATH)
    rev_ok, rev_errs = validate_independent_review(git_commit, fp, expected_report_sha256=report_sha)
    if not rev_ok:
        print(f"ERROR: independent-review.json validation failed: {rev_errs}", file=sys.stderr)
        return 1

    if not BASELINE_MANIFEST_PATH.exists():
        print("ERROR: Missing docs/screenshots/baselines/manifest.json", file=sys.stderr)
        return 1

    gpu_probe = probe_metal_gpu()
    attestation = {
        "schema_version": 1,
        "attested_at": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "verification_report_sha256": report_sha,
        "independent_review_sha256": sha256_file(REVIEW_PATH),
        "baselines_manifest_sha256": sha256_file(BASELINE_MANIFEST_PATH),
        "gpu_device": gpu_probe.get("detail", "Apple Silicon Metal"),
        "os_version": f"{platform.system()} {platform.release()} ({platform.machine()})",
        "capture_sha256s": capture_hashes,
    }
    AUDIT_DIR.mkdir(parents=True, exist_ok=True)
    ATTESTATION_PATH.write_text(json.dumps(attestation, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote GPU attestation: {ATTESTATION_PATH}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="gpui-glass automated design verification")
    parser.add_argument(
        "--mode",
        choices=("full", "static", "ci-gpu-check"),
        default=None,
        help="Verification mode (default: full)",
    )
    parser.add_argument(
        "--update-baselines",
        action="store_true",
        help="Capture fresh GPU screenshots and update docs/screenshots/baselines/",
    )
    parser.add_argument(
        "--reason",
        default="",
        help="Mandatory justification reason when using --update-baselines",
    )
    parser.add_argument(
        "--attest",
        action="store_true",
        help="Write .agents/audit/gpu-attestation.json after verifying report + independent review",
    )
    args = parser.parse_args()

    if args.update_baselines:
        rc = cmd_update_baselines(args.reason)
        if rc != 0:
            return rc
        if args.mode == "full":
            return cmd_mode_full()
        if args.mode == "static":
            return cmd_mode_static()
        if args.mode == "ci-gpu-check":
            return cmd_mode_ci_gpu_check()
        return 0
    if args.attest:
        return cmd_attest()
    mode = args.mode or "full"
    if mode == "static":
        return cmd_mode_static()
    if mode == "ci-gpu-check":
        return cmd_mode_ci_gpu_check()
    return cmd_mode_full()


if __name__ == "__main__":
    sys.exit(main())
