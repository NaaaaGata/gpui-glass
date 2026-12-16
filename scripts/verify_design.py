#!/usr/bin/env python3
"""
Automated design verification harness for gpui-glass.
Pure Python 3 stdlib only (no Pillow/PIL/numpy).
Implements 5 separated quality gates:
  - reference_conformance
  - figma_conformance
  - visual_regression
  - interaction_conformance
  - accessibility_conformance
"""

from __future__ import annotations

import argparse
import ast
import datetime as dt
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
REFERENCE_MATRIX_PATH = AUDIT_DIR / "reference-matrix.json"
FIGMA_CONFORMANCE_PATH = AUDIT_DIR / "figma-conformance.json"
BASELINE_MANIFEST_PATH = BASELINES_DIR / "manifest.json"

REQUIRED_FIGMA_FILE_KEY = "64HIs2JdmDMdPCjaqYEqLh"

REQUIRED_EVALUATOR_ROLES = (
    "apple-reference-challenger",
    "visual-design-critic",
    "geometry-reviewer",
    "interaction-reviewer",
    "gpu-rendering-verifier",
    "accessibility-auditor",
)

ALL_25_COMPONENTS = (
    "NavigationHeader",
    "ScrollContainer",
    "ContinuousCard",
    "ConcentricContainer",
    "InsetGroupedList",
    "SettingsSection",
    "SettingsRow",
    "FormSection",
    "GroupedInlineInput",
    "StandaloneInput",
    "SearchField",
    "SecureInput",
    "MultilineInput",
    "TextInput",
    "CapsuleButton",
    "CircularButton",
    "Avatar",
    "GlassButton",
    "GlassIconButton",
    "Toggle",
    "Slider",
    "SegmentedControl",
    "TabBar",
    "Toolbar",
    "Popover",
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
    ("catalog-structural-mobile-light", ["--tab", "catalog-structural", "--platform", "ios", "--modality", "touch", "--width", "430", "--height", "860"]),
    ("catalog-inputs-mobile-light", ["--tab", "catalog-inputs", "--platform", "ios", "--modality", "touch", "--width", "430", "--height", "860"]),
    ("profile-editor-light", ["--platform", "macos", "--modality", "pointer", "--width", "1024", "--height", "820"]),
    ("profile-editor-dark", ["--platform", "macos", "--modality", "pointer", "--width", "1024", "--height", "820", "--dark"]),
    ("profile-editor-mobile-light", ["--platform", "ios", "--modality", "touch", "--width", "430", "--height", "860"]),
    ("profile-editor-mobile-dark", ["--platform", "ios", "--modality", "touch", "--width", "430", "--height", "860", "--dark"]),
]

REQUIRED_VIEWS: tuple[str, ...] = tuple(view for view, _ in CAPTURE_VIEWS)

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

ANTI_PATTERN_RULES = (
    "grouped_form_grey_box_input",
    "broken_corners_or_concentricity",
    "excessive_borders_and_shadows",
    "inappropriate_liquid_glass",
    "insufficient_touch_target",
    "low_contrast_palette",
    "unnecessary_container_nesting",
)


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


def is_valid_commit_ref(
    recorded_commit: str | None,
    expected_git_commit: str,
    root: Path = REPO_ROOT,
) -> bool:
    if not recorded_commit:
        return False
    if recorded_commit == expected_git_commit:
        return True
    anc = subprocess.run(
        ["git", "merge-base", "--is-ancestor", recorded_commit, expected_git_commit],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if anc.returncode != 0:
        return False
    diff = subprocess.run(
        ["git", "diff", "--name-only", f"{recorded_commit}..{expected_git_commit}"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if diff.returncode != 0:
        return False
    changed = [line.strip() for line in diff.stdout.splitlines() if line.strip()]
    allowed = {
        ".agents/audit/verification-report.json",
        ".agents/audit/independent-review.json",
        ".agents/audit/gpu-attestation.json",
    }
    return bool(changed) and all(path in allowed for path in changed)


def compute_source_tree_fingerprint(root: Path = REPO_ROOT) -> str:
    """
    Deterministic SHA-256 over:
    crates/, apps/, examples/, scripts/ (including test_harness_detection.py),
    .agents/rules/, .agents/skills/, .agents/agents/, .agents/hooks*, docs/screenshots/baselines/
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
# Reusable Static Reference Conformance Analyzer (Source + Spec Dict)
# ---------------------------------------------------------------------------

def _strip_rust_comments_keep_lines(src: str) -> str:
    """Strips Rust // and /* */ comments while preserving newline line numbers."""
    out: list[str] = []
    i = 0
    n = len(src)
    in_str = False
    in_line_comment = False
    block_depth = 0
    while i < n:
        ch = src[i]
        nxt = src[i + 1] if i + 1 < n else ""
        if in_line_comment:
            if ch == "\n":
                in_line_comment = False
                out.append("\n")
            else:
                out.append(" ")
            i += 1
            continue
        if block_depth > 0:
            if ch == "/" and nxt == "*":
                block_depth += 1
                out.extend((" ", " "))
                i += 2
            elif ch == "*" and nxt == "/":
                block_depth -= 1
                out.extend((" ", " "))
                i += 2
            elif ch == "\n":
                out.append("\n")
                i += 1
            else:
                out.append(" ")
                i += 1
            continue
        if in_str:
            out.append(ch)
            if ch == "\\" and i + 1 < n:
                out.append(src[i + 1])
                i += 2
                continue
            if ch == '"':
                in_str = False
            i += 1
            continue
        if ch == '"':
            in_str = True
            out.append(ch)
            i += 1
            continue
        if ch == "/" and nxt == "/":
            in_line_comment = True
            out.extend((" ", " "))
            i += 2
            continue
        if ch == "/" and nxt == "*":
            block_depth = 1
            out.extend((" ", " "))
            i += 2
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def _strip_rust_test_modules(src: str) -> str:
    """Removes #[cfg(test)] mod tests { ... } blocks so unit-test helper strings don't trigger."""
    idx = src.find("#[cfg(test)]")
    if idx == -1:
        return src
    return src[:idx]


def _extract_builder_chain(code: str, start_idx: int) -> str:
    """Extracts a method-builder expression starting at start_idx across balanced () / {}."""
    paren = 0
    brace = 0
    in_str = False
    i = start_idx
    n = len(code)
    saw_paren = False
    while i < n:
        ch = code[i]
        if in_str:
            if ch == "\\" and i + 1 < n:
                i += 2
                continue
            if ch == '"':
                in_str = False
            i += 1
            continue
        if ch == '"':
            in_str = True
            i += 1
            continue
        if ch == "(":
            paren += 1
            saw_paren = True
        elif ch == ")":
            if paren == 0:
                break
            paren -= 1
        elif ch == "{":
            brace += 1
        elif ch == "}":
            if brace == 0:
                break
            brace -= 1
        elif ch in (";", ",") and paren == 0 and brace == 0 and saw_paren:
            break
        i += 1
    return code[start_idx:i]


def _parse_hex_rgba(hex_str: str) -> tuple[float, float, float, float]:
    s = hex_str.strip().lstrip("#")
    if len(s) == 6:
        s += "FF"
    if len(s) != 8:
        raise ValueError(f"Invalid hex color: {hex_str}")
    r = int(s[0:2], 16) / 255.0
    g = int(s[2:4], 16) / 255.0
    b = int(s[4:6], 16) / 255.0
    a = int(s[6:8], 16) / 255.0
    return (r, g, b, a)


def _srgb_to_linear(c: float) -> float:
    c = max(0.0, min(1.0, c))
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def wcag_contrast_ratio_hex(fg_hex: str, bg_hex: str) -> float:
    fr, fg, fb, fa = _parse_hex_rgba(fg_hex)
    br, bg, bb, _ = _parse_hex_rgba(bg_hex)
    cr = fr * fa + br * (1.0 - fa)
    cg = fg * fa + bg * (1.0 - fa)
    cb = fb * fa + bb * (1.0 - fa)
    l1 = 0.2126 * _srgb_to_linear(cr) + 0.7152 * _srgb_to_linear(cg) + 0.0722 * _srgb_to_linear(cb)
    l2 = 0.2126 * _srgb_to_linear(br) + 0.7152 * _srgb_to_linear(bg) + 0.0722 * _srgb_to_linear(bb)
    hi, lo = (l1, l2) if l1 >= l2 else (l2, l1)
    return (hi + 0.05) / (lo + 0.05)


def analyze_design_conformance(source_text: str, rel_path: str) -> list[dict[str, Any]]:
    """
    Scans Rust source text for the 7 Apple HIG / clean-room anti-patterns.
    Returns a list of violation dicts: {rule_id, file, line, detail}.
    """
    violations: list[dict[str, Any]] = []
    norm_path = rel_path.replace("\\", "/")
    cleaned = _strip_rust_test_modules(_strip_rust_comments_keep_lines(source_text))

    def line_of(offset: int) -> int:
        return cleaned.count("\n", 0, offset) + 1

    def add(rule_id: str, offset: int, detail: str) -> None:
        violations.append(
            {
                "rule_id": rule_id,
                "file": norm_path,
                "line": line_of(offset),
                "detail": detail,
            }
        )

    # 1. grouped_form_grey_box_input: Filled/Outlined TextInput inside FormSection or InsetGroupedList,
    #    or Material-style .border_b(...) underline inside TextInputVariant::Borderless
    for m in re.finditer(r"\b(?:FormSection|InsetGroupedList)::new\b", cleaned):
        chain = _extract_builder_chain(cleaned, m.start())
        if re.search(
            r"TextInput::(?:filled|outlined)\b|TextInputVariant::(?:Filled|Outlined)\b",
            chain,
        ):
            add(
                "grouped_form_grey_box_input",
                m.start(),
                "Filled/Outlined boxed TextInput placed inside FormSection or InsetGroupedList",
            )

    for m in re.finditer(r"TextInputVariant::Borderless\s*=>\s*\{", cleaned):
        brace_start = cleaned.find("{", m.start())
        depth = 0
        end = brace_start
        while end < len(cleaned):
            if cleaned[end] == "{":
                depth += 1
            elif cleaned[end] == "}":
                depth -= 1
                if depth == 0:
                    end += 1
                    break
            end += 1
        arm_body = cleaned[brace_start:end]
        if ".border_b(" in arm_body:
            add(
                "grouped_form_grey_box_input",
                m.start(),
                "Material bottom-border underline (.border_b) inside TextInputVariant::Borderless",
            )

    # 2. broken_corners_or_concentricity: circular .rounded() on panels/cards/sections/popovers/
    #    focus_ring_overlay/glass controls, smoothing < 0.65, or r_inner > max(0, r_outer - pad)
    for m in re.finditer(r"\bfn\s+focus_ring_overlay\b[^{]*\{", cleaned):
        brace_start = cleaned.find("{", m.start())
        depth = 0
        end = brace_start
        while end < len(cleaned):
            if cleaned[end] == "{":
                depth += 1
            elif cleaned[end] == "}":
                depth -= 1
                if depth == 0:
                    end += 1
                    break
            end += 1
        fn_body = cleaned[brace_start:end]
        if re.search(r"\.rounded\s*\(", fn_body) and "continuous_rounded" not in fn_body:
            add(
                "broken_corners_or_concentricity",
                m.start(),
                "Circular .rounded() inside focus_ring_overlay instead of continuous_rounded()",
            )

    if norm_path.endswith(("button.rs", "icon_button.rs", "popover.rs", "segmented_control.rs")):
        for rm in re.finditer(r"\.rounded(?:_md|_lg|_xl|_2xl)?\s*\(", cleaned):
            call_txt = _extract_builder_chain(cleaned, rm.start())
            if "px(99.0)" in call_txt or "(99.0)" in call_txt:
                continue
            add(
                "broken_corners_or_concentricity",
                rm.start(),
                f"Circular {call_txt.splitlines()[0].strip()} on continuous/squircle glass component",
            )
    for m in re.finditer(
        r"\b(?:ContinuousCard|InsetGroupedList|SettingsSection|FormSection|ConcentricContainer|Popover)::new\b",
        cleaned,
    ):
        chain = _extract_builder_chain(cleaned, m.start())
        if re.search(r"\.rounded(?:_md|_lg|_xl|_2xl)?\s*\(", chain):
            add(
                "broken_corners_or_concentricity",
                m.start(),
                "Non-continuous circular .rounded() applied to continuous panel/section/card",
            )
        sm_match = re.search(r"\.(?:smoothing|corner_smoothing)\s*\(\s*([0-9.]+)\s*\)", chain)
        if sm_match and float(sm_match.group(1)) < 0.65:
            add(
                "broken_corners_or_concentricity",
                m.start(),
                f"Corner smoothing {sm_match.group(1)} < 0.65 on panel/section/card",
            )

    for m in re.finditer(
        r"ConcentricContainer::new\s*\([^,]+,\s*([0-9]+(?:\.[0-9]+)?)\s*,\s*([0-9]+(?:\.[0-9]+)?)\s*\)",
        cleaned,
    ):
        outer_r = float(m.group(1))
        pad = float(m.group(2))
        chain = _extract_builder_chain(cleaned, m.start())
        inner_matches = re.findall(
            r"\.(?:continuous_rounded|radius)\s*\(\s*([0-9]+(?:\.[0-9]+)?)",
            chain[len(m.group(0)) :],
        )
        max_inner = max(0.0, outer_r - pad)
        for inner_s in inner_matches:
            inner_r = float(inner_s)
            if inner_r > max_inner + 0.01:
                add(
                    "broken_corners_or_concentricity",
                    m.start(),
                    f"Concentric radius violation: r_inner={inner_r} > max(0, {outer_r} - {pad})={max_inner}",
                )

    # 3. excessive_borders_and_shadows: thick borders (>=2px) or shadows on structural grouped containers,
    #    or nested glass controls missing without_outer_shadow()
    for m in re.finditer(
        r"\b(?:InsetGroupedList|SettingsSection|FormSection|ContinuousCard)::new\b",
        cleaned,
    ):
        chain = _extract_builder_chain(cleaned, m.start())
        # Inspect container's own styling methods (before nested .child/.row children)
        own_prefix = re.split(r"\.(?:child|children|row|rows)\s*\(", chain, maxsplit=1)[0]
        if re.search(r"\.(?:shadow|with_drop_shadow)\s*\(|BoxShadow\s*\{", own_prefix):
            add(
                "excessive_borders_and_shadows",
                m.start(),
                "Drop shadow applied to structural grouped container/card",
            )
        for bm in re.finditer(r"\.border(?:_w)?\s*\(\s*(?:px\s*\()?\s*([0-9]+(?:\.[0-9]+)?)", own_prefix):
            if float(bm.group(1)) >= 2.0:
                add(
                    "excessive_borders_and_shadows",
                    m.start(),
                    f"Thick border ({bm.group(1)}px >= 2.0px) on structural grouped container",
                )

    if norm_path.endswith(("toolbar.rs", "segmented_control.rs", "tab_bar.rs", "toggle.rs")):
        glass_calls = len(re.findall(r"\b(?:paint_glass_surface|glass_surface)\s*\(", cleaned))
        if glass_calls >= 2 and "without_outer_shadow" not in cleaned:
            add(
                "excessive_borders_and_shadows",
                0,
                "Nested glass surfaces missing GlassMaterial::without_outer_shadow()",
            )

    # 4. inappropriate_liquid_glass: glass on geometry-only code or structural content containers
    is_geometry_only_target = norm_path.startswith("examples/profile-editor/") or norm_path in (
        "crates/liquid-glass-ui/src/components/containers.rs",
        "crates/liquid-glass-ui/src/components/grouped_list.rs",
        "crates/liquid-glass-ui/src/components/inputs.rs",
        "crates/liquid-glass-ui/src/components/surface_controls.rs",
        "crates/liquid-glass-ui/src/components/text_input.rs",
    )
    if is_geometry_only_target:
        gm = re.search(
            r"\b(?:glass_surface|paint_glass_surface|GlassMaterial|GlassTheme|liquid_glass_engine)\b",
            cleaned,
        )
        if gm:
            add(
                "inappropriate_liquid_glass",
                gm.start(),
                f"Liquid Glass symbol '{gm.group(0)}' used in Geometry-only/structural module",
            )
    for m in re.finditer(
        r"\b(?:FormSection|InsetGroupedList|SettingsSection|ContinuousCard|SettingsRow)::new\b",
        cleaned,
    ):
        chain = _extract_builder_chain(cleaned, m.start())
        if re.search(r"\b(?:glass_surface|paint_glass_surface|GlassMaterial::preset)\b", chain):
            add(
                "inappropriate_liquid_glass",
                m.start(),
                "Liquid Glass applied directly inside structural content container",
            )

    # 5. insufficient_touch_target: <28px desktop interactive control or <44px mobile interactive control
    for m in re.finditer(
        r"\b(?:CapsuleButton|CircularButton|GlassButton|GlassIconButton|SettingsRow|StandaloneInput|SearchField|SecureInput|Slider|Toggle|TabBar|SegmentedControl)::new\b",
        cleaned,
    ):
        chain = _extract_builder_chain(cleaned, m.start())
        for hm in re.finditer(
            r"\.(?:height|min_height|diameter)\s*\(\s*([0-9]+(?:\.[0-9]+)?)\s*\)",
            chain,
        ):
            val = float(hm.group(1))
            if val < 28.0:
                add(
                    "insufficient_touch_target",
                    m.start(),
                    f"Interactive control height/diameter {val}px < 28px minimum",
                )

    if norm_path.startswith("examples/profile-editor/"):
        for m in re.finditer(r"\bif\s+is_mobile\s*\{", cleaned):
            brace_start = cleaned.find("{", m.start())
            depth = 0
            end = brace_start
            while end < len(cleaned):
                if cleaned[end] == "{":
                    depth += 1
                elif cleaned[end] == "}":
                    depth -= 1
                    if depth == 0:
                        end += 1
                        break
                end += 1
            mobile_block = cleaned[brace_start:end]
            for bm in re.finditer(
                r"\b(?:CapsuleButton|CircularButton|SettingsRow)::new\b",
                mobile_block,
            ):
                chain = _extract_builder_chain(mobile_block, bm.start())
                for hm in re.finditer(
                    r"\.(?:height|min_height|diameter)\s*\(\s*([0-9]+(?:\.[0-9]+)?)\s*\)",
                    chain,
                ):
                    if float(hm.group(1)) < 44.0:
                        add(
                            "insufficient_touch_target",
                            m.start() + bm.start(),
                            f"Mobile (<640px) control height {hm.group(1)}px < 44.0px minimum",
                        )
                if "SurfaceButtonSize::Small" in chain and not re.search(
                    r"\.(?:height|diameter)\s*\([^;]*(?:4[4-9]|[5-9][0-9])", chain
                ):
                    add(
                        "insufficient_touch_target",
                        m.start() + bm.start(),
                        "Mobile (<640px) button uses SurfaceButtonSize::Small (<44px) without >=44px height override",
                    )

    # 6. low_contrast_palette: detect pre-WCAG low-contrast tokens inside SurfacePalette/GlassPalette
    if norm_path in ("crates/liquid-glass-ui/src/theme.rs", "crates/liquid-glass-engine/src/contrast.rs"):
        for m in re.finditer(r"rgba\(\s*(0x[0-9A-Fa-f]{8})\s*\)", cleaned):
            hex_val = m.group(1).upper()
            if hex_val in ("0X0A7AFFFF", "0X9A9AA2FF", "0X30C95AFF", "0XE5484DFF", "0X52525AC8"):
                add(
                    "low_contrast_palette",
                    m.start(),
                    f"Pre-WCAG low-contrast palette color {hex_val} detected",
                )

    # 7. unnecessary_container_nesting: ContinuousCard inside ContinuousCard, or InsetGroupedList
    #    nested inside ContinuousCard / InsetGroupedList (excluding SettingsSection internal delegation)
    for m in re.finditer(r"\bContinuousCard::new\b", cleaned):
        chain = _extract_builder_chain(cleaned, m.start())
        rest = chain[len(m.group(0)) :]
        if re.search(r"\b(?:ContinuousCard|InsetGroupedList|FormSection|SettingsSection)::new\b", rest):
            add(
                "unnecessary_container_nesting",
                m.start(),
                "Nested ContinuousCard / InsetGroupedList inside ContinuousCard",
            )
    for m in re.finditer(r"\bInsetGroupedList::new\b", cleaned):
        chain = _extract_builder_chain(cleaned, m.start())
        rest = chain[len(m.group(0)) :]
        if re.search(r"\b(?:InsetGroupedList|ContinuousCard)::new\b", rest):
            add(
                "unnecessary_container_nesting",
                m.start(),
                "Nested InsetGroupedList / ContinuousCard inside InsetGroupedList",
            )

    return violations


def audit_spec_dict(spec: dict[str, Any]) -> list[dict[str, Any]]:
    """
    Audits a declarative component/screen spec dict against all 7 anti-patterns.
    Enables deterministic positive/negative unit testing without polluting production code.
    """
    violations: list[dict[str, Any]] = []

    def add(rule_id: str, detail: str) -> None:
        violations.append({"rule_id": rule_id, "detail": detail})

    container = str(spec.get("container") or "")
    children = spec.get("children") or []

    # 1. grouped_form_grey_box_input
    if spec.get("border_b") is True and spec.get("input_variant") == "Borderless":
        add("grouped_form_grey_box_input", "Material .border_b() underline on Borderless TextInput")
    if container in ("FormSection", "InsetGroupedList"):
        if spec.get("input_variant") in ("Filled", "Outlined") or spec.get("boxed") is True:
            add("grouped_form_grey_box_input", f"{container} contains boxed input")
        for ch in children:
            if isinstance(ch, dict) and (
                ch.get("input_variant") in ("Filled", "Outlined")
                or ch.get("variant") in ("Filled", "Outlined")
                or ch.get("boxed") is True
            ):
                add("grouped_form_grey_box_input", f"{container} child uses boxed input variant")

    # 2. broken_corners_or_concentricity
    if "outer_radius" in spec and "padding" in spec and "inner_radius" in spec:
        outer_r = float(spec["outer_radius"])
        pad = float(spec["padding"])
        inner_r = float(spec["inner_radius"])
        max_allowed = max(0.0, outer_r - pad)
        if inner_r > max_allowed + 0.01:
            add(
                "broken_corners_or_concentricity",
                f"r_inner={inner_r} > max(0, {outer_r} - {pad})={max_allowed}",
            )
    if spec.get("focus_ring_circular") is True:
        add("broken_corners_or_concentricity", "Circular focus ring on continuous/squircle component")
    if spec.get("kind") in ("card", "section", "panel", "popover") and spec.get("smoothing") is not None:
        if float(spec["smoothing"]) < 0.65:
            add("broken_corners_or_concentricity", f"smoothing={spec['smoothing']} < 0.65")

    # 3. excessive_borders_and_shadows
    if container in ("InsetGroupedList", "SettingsSection", "FormSection", "ContinuousCard"):
        if float(spec.get("border_width", 0.0)) >= 2.0 or spec.get("has_shadow") is True:
            add("excessive_borders_and_shadows", f"Excessive border or shadow on {container}")
    if spec.get("nested_glass") is True and not spec.get("without_outer_shadow", False):
        add("excessive_borders_and_shadows", "Nested glass control missing without_outer_shadow()")

    # 4. inappropriate_liquid_glass
    if spec.get("uses_glass") is True and (
        container in ("InsetGroupedList", "SettingsSection", "FormSection", "ContinuousCard", "SettingsRow")
        or spec.get("mode") == "geometry_only"
    ):
        add("inappropriate_liquid_glass", "Liquid Glass used on content container or geometry-only mode")

    # 5. insufficient_touch_target
    if spec.get("interactive") is True and "height" in spec:
        vw = float(spec.get("viewport_width", 1280.0))
        h = float(spec["height"])
        modality = str(spec.get("modality") or "").strip().lower()
        platform_name = str(spec.get("platform") or "").strip().lower()
        if modality in ("touch", "hybrid"):
            min_h = 44.0
        elif modality == "pointer" and platform_name == "macos":
            min_h = 28.0
        else:
            min_h = 44.0 if vw < 640.0 else 28.0
        if h < min_h:
            add(
                "insufficient_touch_target",
                f"height {h}px < {min_h}px (viewport={vw}px, platform={platform_name or 'auto'}, modality={modality or 'auto'})",
            )

    # 6. low_contrast_palette
    if "fg_hex" in spec and "bg_hex" in spec:
        ratio = wcag_contrast_ratio_hex(str(spec["fg_hex"]), str(spec["bg_hex"]))
        kind = str(spec.get("contrast_kind", "normal_text"))
        min_ratio = 3.0 if kind in ("large_text", "ui", "focus") else 4.5
        if ratio < min_ratio:
            add("low_contrast_palette", f"WCAG ratio {ratio:.2f}:1 < {min_ratio:.2f}:1")

    # 7. unnecessary_container_nesting
    if container in ("ContinuousCard", "InsetGroupedList"):
        def _has_nested_container(node_list: list[Any]) -> bool:
            for item in node_list:
                if not isinstance(item, dict):
                    continue
                if item.get("container") in ("ContinuousCard", "InsetGroupedList"):
                    return True
                if _has_nested_container(item.get("children") or []):
                    return True
            return False

        if _has_nested_container(children):
            add("unnecessary_container_nesting", f"Nested card/grouped-list inside {container}")

    return violations


def run_production_anti_pattern_scan(root: Path = REPO_ROOT) -> dict[str, Any]:
    scan_roots = [
        root / "crates" / "liquid-glass-ui" / "src",
        root / "apps" / "gallery" / "src",
        root / "examples" / "profile-editor" / "src",
    ]
    violations: list[dict[str, Any]] = []
    scanned = 0
    for sr in scan_roots:
        if not sr.is_dir():
            continue
        for rs_file in sorted(sr.rglob("*.rs")):
            rel = rs_file.relative_to(root).as_posix()
            scanned += 1
            violations.extend(analyze_design_conformance(rs_file.read_text(encoding="utf-8"), rel))

    return {
        "status": "PASS" if not violations else "FAIL",
        "files_scanned": scanned,
        "violations": violations,
    }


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
        pos = chunk_end + 4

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

        if ftype == 0:
            dst[:] = src
        elif ftype == 1:
            for i in range(bpp):
                dst[i] = src[i]
            for i in range(bpp, stride):
                dst[i] = (src[i] + dst[i - bpp]) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                dst[i] = (src[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(bpp):
                dst[i] = (src[i] + (prev[i] >> 1)) & 0xFF
            for i in range(bpp, stride):
                dst[i] = (src[i] + ((dst[i - bpp] + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:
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
        raw_rows[dst_off] = 0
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

    step_px = max(1, total_pixels // 200_000)
    step_bytes = step_px * 4
    r_slice = rgba[0::step_bytes]
    g_slice = rgba[1::step_bytes]
    b_slice = rgba[2::step_bytes]
    a_slice = rgba[3::step_bytes]

    n = len(r_slice)
    max_span = float(max(max(r_slice) - min(r_slice), max(g_slice) - min(g_slice), max(b_slice) - min(b_slice)))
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
        if max(dr, dg, db, da) > CHANNEL_DIFF_TOLERANCE:
            changed_pixels += 1
            if diff_buf is not None:
                diff_buf[i] = 255
                diff_buf[i + 1] = 48
                diff_buf[i + 2] = 64
                diff_buf[i + 3] = 255
        elif diff_buf is not None:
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
# Static, Harness, Reference Matrix & Figma Conformance Checks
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

    for ref_name in (
        "apple-hig-checklist.md",
        "evidence-schema.md",
        "platform-rules-ios-vs-macos.md",
        "apple-reference-matrix.md",
    ):
        ref_path = REPO_ROOT / ".agents" / "skills" / "design-audit" / "references" / ref_name
        if not ref_path.exists() or ref_path.stat().st_size == 0:
            errors.append(f"Missing or empty .agents/skills/design-audit/references/{ref_name}")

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

    det_script = REPO_ROOT / "scripts" / "test_harness_detection.py"
    if not det_script.exists() or det_script.stat().st_size == 0:
        errors.append("Missing scripts/test_harness_detection.py")

    for test_rel in (
        "crates/liquid-glass-ui/tests/design_system_audit.rs",
        "crates/liquid-glass-ui/tests/reference_conformance_probes.rs",
        "crates/liquid-glass-engine/tests/glass_design_audit.rs",
    ):
        tp = REPO_ROOT / test_rel
        if not tp.exists():
            errors.append(f"Missing {test_rel}")
        elif "#[ignore" in tp.read_text(encoding="utf-8"):
            errors.append(f"{test_rel} contains forbidden #[ignore]")

    return {"status": "PASS" if not errors else "FAIL", "errors": errors}


def validate_reference_matrix() -> dict[str, Any]:
    if not REFERENCE_MATRIX_PATH.exists():
        return {"status": "FAIL", "errors": ["Missing .agents/audit/reference-matrix.json"]}
    try:
        data = json.loads(REFERENCE_MATRIX_PATH.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return {"status": "FAIL", "errors": [f"Invalid reference-matrix.json: {exc}"]}

    errors: list[str] = []
    comps = data.get("components")
    if isinstance(comps, dict):
        comp_map = comps
    elif isinstance(comps, list):
        comp_map = {
            c.get("component") or c.get("name"): c
            for c in comps
            if isinstance(c, dict) and (c.get("component") or c.get("name"))
        }
    else:
        comp_map = {}

    missing = [c for c in ALL_25_COMPONENTS if c not in comp_map]
    if missing:
        errors.append(f"reference-matrix.json missing components: {missing}")

    for cname, entry in comp_map.items():
        if not isinstance(entry, dict):
            errors.append(f"reference-matrix.json invalid entry for {cname}")
            continue
        status = str(entry.get("status") or "").upper()
        if not status:
            errors.append(f"reference-matrix.json {cname} missing status")
        elif status == "FAIL":
            errors.append(f"reference-matrix.json {cname} status=FAIL")

    return {
        "status": "PASS" if not errors else "FAIL",
        "component_count": len(comp_map),
        "errors": errors,
    }


def validate_figma_conformance() -> dict[str, Any]:
    if not FIGMA_CONFORMANCE_PATH.exists():
        return {
            "status": "FAIL",
            "errors": ["Missing .agents/audit/figma-conformance.json"],
        }
    try:
        data = json.loads(FIGMA_CONFORMANCE_PATH.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return {"status": "FAIL", "errors": [f"Invalid figma-conformance.json: {exc}"]}

    errors: list[str] = []
    file_key = data.get("file_key") or data.get("fileKey")
    if file_key != REQUIRED_FIGMA_FILE_KEY:
        errors.append(f"figma-conformance.json file_key={file_key!r} != {REQUIRED_FIGMA_FILE_KEY!r}")

    node_ids = (
        data.get("inspected_node_ids")
        or data.get("inspected_nodes")
        or data.get("nodes")
        or []
    )
    if not isinstance(node_ids, list) or len(node_ids) == 0:
        errors.append("figma-conformance.json inspected node IDs list is empty")

    drifts = (
        data.get("superseded_drifts")
        or data.get("hig_supersessions")
        or data.get("drift_reasons")
        or []
    )
    status = str(data.get("status") or "").upper()
    if status not in ("PASS", "PASS_WITH_HIG_SUPERSESSION"):
        errors.append(f"figma-conformance.json status={status!r} not PASS or PASS_WITH_HIG_SUPERSESSION")
    elif status == "PASS":
        if isinstance(drifts, list) and len(drifts) > 0:
            errors.append("figma-conformance.json status='PASS' requires empty superseded_drifts / drift_reasons")
    elif status == "PASS_WITH_HIG_SUPERSESSION":
        if not drifts:
            errors.append("PASS_WITH_HIG_SUPERSESSION requires documented superseded_drifts / drift_reasons")

    return {
        "status": "PASS" if not errors else "FAIL",
        "gate_status": status if not errors else "FAIL",
        "file_key": file_key,
        "inspected_count": len(node_ids) if isinstance(node_ids, list) else 0,
        "errors": errors,
    }


def run_detection_suite() -> dict[str, Any]:
    det_script = REPO_ROOT / "scripts" / "test_harness_detection.py"
    if not det_script.exists():
        return {"status": "FAIL", "returncode": 1, "output_tail": "scripts/test_harness_detection.py missing"}
    rc, out, err = run_cmd([sys.executable, str(det_script)], timeout=120)
    combined = (out + "\n" + err).strip()
    return {
        "status": "PASS" if rc == 0 else "FAIL",
        "returncode": rc,
        "output_tail": "\n".join(combined.splitlines()[-25:]),
    }


def run_static_checks() -> dict[str, Any]:
    return {
        "component_inventory": check_component_inventory(),
        "cjk_font": check_cjk_font_usage(),
        "corner_smoothing": check_corner_smoothing_consistency(),
        "geometry_isolation_static": check_geometry_isolation_static(),
        "harness_integrity": check_harness_integrity(),
        "production_anti_pattern_scan": run_production_anti_pattern_scan(),
        "detection_suite": run_detection_suite(),
        "reference_matrix": validate_reference_matrix(),
        "figma_conformance": validate_figma_conformance(),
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
        (
            "reference_conformance_probes",
            [
                "cargo",
                "test",
                "-p",
                "liquid-glass-ui",
                "--test",
                "reference_conformance_probes",
            ],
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
    if view_name.startswith("profile-editor-"):
        cmd = [
            "cargo",
            "run",
            "--manifest-path",
            "examples/profile-editor/Cargo.toml",
            "--features",
            "capture",
            "--",
            *extra_args,
            "--dump-png",
            str(out_png),
        ]
    else:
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
    for build_cmd in (
        ["cargo", "build", "-p", "liquid-glass-gallery", "--features", "capture"],
        ["cargo", "build", "--manifest-path", "examples/profile-editor/Cargo.toml", "--features", "capture"],
    ):
        build_rc, build_out, build_err = run_cmd(build_cmd, timeout=600)
        if build_rc != 0:
            tail = "\n".join((build_out + "\n" + build_err).splitlines()[-30:])
            return False, f"CAPTURE_BUILD_FAILED ({' '.join(build_cmd)}): {tail}", []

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
# Independent Review, Attestation & 5 Separated Gates
# ---------------------------------------------------------------------------

def _extract_role_map(review: dict[str, Any]) -> dict[str, dict[str, Any]]:
    roles_obj = review.get("roles")
    if isinstance(roles_obj, list):
        return {
            str(r.get("role")): r
            for r in roles_obj
            if isinstance(r, dict) and r.get("role")
        }
    if isinstance(roles_obj, dict):
        return {k: v for k, v in roles_obj.items() if isinstance(v, dict)}
    evals_obj = review.get("evaluators")
    if isinstance(evals_obj, dict):
        out: dict[str, dict[str, Any]] = {}
        for k, v in evals_obj.items():
            if isinstance(v, dict):
                out[k] = v
            elif isinstance(v, str):
                out[k] = {"verdict": v}
        return out
    return {}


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
    if not is_valid_commit_ref(review.get("git_commit"), expected_git_commit):
        errors.append("independent-review.json git_commit mismatch")
    if review.get("source_tree_fingerprint") != expected_fingerprint:
        errors.append("independent-review.json source_tree_fingerprint mismatch")
    if expected_report_sha256 and review.get("verification_report_sha256") != expected_report_sha256:
        errors.append("independent-review.json verification_report_sha256 mismatch")
    if REFERENCE_MATRIX_PATH.exists() and review.get("reference_matrix_sha256") != sha256_file(REFERENCE_MATRIX_PATH):
        errors.append("independent-review.json reference_matrix_sha256 mismatch")
    if FIGMA_CONFORMANCE_PATH.exists() and review.get("figma_conformance_sha256") != sha256_file(FIGMA_CONFORMANCE_PATH):
        errors.append("independent-review.json figma_conformance_sha256 mismatch")
    if review.get("reviewer_separated_from_implementer") is not True:
        errors.append("reviewer_separated_from_implementer must be true")
    if review.get("overall_verdict") != "PASS":
        errors.append(f"independent-review.json overall_verdict={review.get('overall_verdict')} != PASS")

    role_map = _extract_role_map(review)
    for role in REQUIRED_EVALUATOR_ROLES:
        r_entry = role_map.get(role)
        if not isinstance(r_entry, dict):
            errors.append(f"independent-review.json missing role {role}")
            continue
        if r_entry.get("verdict") != "PASS":
            errors.append(f"independent-review.json role {role} verdict={r_entry.get('verdict')} != PASS")
        ev = r_entry.get("evidence")
        if not isinstance(ev, list) or len(ev) == 0:
            errors.append(f"independent-review.json role {role} missing non-empty evidence array")

    for finding in review.get("findings", []):
        if not isinstance(finding, dict):
            continue
        sev = str(finding.get("severity", "")).lower()
        status = str(finding.get("status", "unresolved")).lower()
        resolved_flag = finding.get("resolved")
        is_resolved = status == "resolved" or resolved_flag is True
        if sev in ("critical", "major") and not is_resolved:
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
    if not is_valid_commit_ref(att.get("git_commit"), expected_git_commit):
        errors.append("gpu-attestation.json git_commit mismatch")
    if not BASELINE_MANIFEST_PATH.exists():
        errors.append("Missing docs/screenshots/baselines/manifest.json")
    else:
        man_sha = sha256_file(BASELINE_MANIFEST_PATH)
        if att.get("baselines_manifest_sha256") != man_sha:
            errors.append("gpu-attestation.json baselines_manifest_sha256 mismatch")

    if not REFERENCE_MATRIX_PATH.exists():
        errors.append("Missing .agents/audit/reference-matrix.json")
    elif att.get("reference_matrix_sha256") != sha256_file(REFERENCE_MATRIX_PATH):
        errors.append("gpu-attestation.json reference_matrix_sha256 mismatch")

    if not FIGMA_CONFORMANCE_PATH.exists():
        errors.append("Missing .agents/audit/figma-conformance.json")
    elif att.get("figma_conformance_sha256") != sha256_file(FIGMA_CONFORMANCE_PATH):
        errors.append("gpu-attestation.json figma_conformance_sha256 mismatch")

    rev_ok, rev_errs = validate_independent_review(expected_git_commit, expected_fingerprint)
    if not rev_ok:
        errors.extend(rev_errs)
    elif REVIEW_PATH.exists() and att.get("independent_review_sha256") != sha256_file(REVIEW_PATH):
        errors.append("gpu-attestation.json independent_review_sha256 mismatch")

    return len(errors) == 0, errors


def compute_five_gates(
    mode: str,
    static_checks: dict[str, Any],
    cargo_checks: dict[str, Any],
    gpu_ok: bool,
    gpu_status: str,
) -> dict[str, str]:
    # 1. reference_conformance — strictly independent of visual_regression!
    ref_ok = (
        static_checks.get("production_anti_pattern_scan", {}).get("status") == "PASS"
        and static_checks.get("detection_suite", {}).get("status") == "PASS"
        and static_checks.get("reference_matrix", {}).get("status") == "PASS"
        and static_checks.get("harness_integrity", {}).get("status") == "PASS"
        and cargo_checks.get("reference_conformance_probes", {}).get("status") == "PASS"
    )
    if mode == "full" and REVIEW_PATH.exists():
        try:
            rev = json.loads(REVIEW_PATH.read_text(encoding="utf-8"))
            if rev.get("source_tree_fingerprint") == compute_source_tree_fingerprint():
                challenger = _extract_role_map(rev).get("apple-reference-challenger", {})
                if challenger.get("verdict") != "PASS":
                    ref_ok = False
        except Exception:
            ref_ok = False

    # 2. figma_conformance
    fig_check = static_checks.get("figma_conformance", {})
    figma_gate = fig_check.get("gate_status", "FAIL") if fig_check.get("status") == "PASS" else "FAIL"

    # 3. visual_regression
    if mode == "static":
        visual_gate = "SKIPPED_STATIC_MODE"
    elif gpu_ok:
        visual_gate = "PASS"
    else:
        visual_gate = gpu_status or "FAIL"

    # 4. interaction_conformance
    inter_ok = (
        cargo_checks.get("liquid_glass_ui_no_default_tests", {}).get("status") == "PASS"
        and cargo_checks.get("workspace_tests", {}).get("status") == "PASS"
        and cargo_checks.get("reference_conformance_probes", {}).get("status") == "PASS"
        and static_checks.get("cjk_font", {}).get("status") == "PASS"
        and static_checks.get("corner_smoothing", {}).get("status") == "PASS"
    )

    # 5. accessibility_conformance
    a11y_violations = [
        v
        for v in static_checks.get("production_anti_pattern_scan", {}).get("violations", [])
        if v.get("rule_id") in ("insufficient_touch_target", "low_contrast_palette")
    ]
    a11y_ok = (
        cargo_checks.get("liquid_glass_ui_no_default_tests", {}).get("status") == "PASS"
        and cargo_checks.get("workspace_tests", {}).get("status") == "PASS"
        and cargo_checks.get("reference_conformance_probes", {}).get("status") == "PASS"
        and len(a11y_violations) == 0
    )

    return {
        "reference_conformance": "PASS" if ref_ok else "FAIL",
        "figma_conformance": figma_gate,
        "visual_regression": visual_gate,
        "interaction_conformance": "PASS" if inter_ok else "FAIL",
        "accessibility_conformance": "PASS" if a11y_ok else "FAIL",
    }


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

    gates = compute_five_gates("full", static_checks, cargo_checks, gpu_ok, gpu_status)
    static_ok = all(v.get("status") == "PASS" for v in static_checks.values())
    cargo_ok = all(v.get("status") == "PASS" for v in cargo_checks.values())
    gates_ok = (
        gates["reference_conformance"] == "PASS"
        and gates["figma_conformance"] in ("PASS", "PASS_WITH_HIG_SUPERSESSION")
        and gates["visual_regression"] == "PASS"
        and gates["interaction_conformance"] == "PASS"
        and gates["accessibility_conformance"] == "PASS"
    )
    overall_ok = static_ok and cargo_ok and gpu_ok and gates_ok

    report = {
        "schema_version": 2,
        "mode": "full",
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS" if overall_ok else "FAIL",
        "gpu_verified": gpu_ok,
        "gpu_verification_status": gpu_status,
        "gpu_probe": gpu_probe,
        "gates": gates,
        "checks": {
            "static": static_checks,
            "cargo": cargo_checks,
        },
        "captures": captures,
    }
    write_report(report)
    print(
        json.dumps(
            {
                "overall_status": report["overall_status"],
                "gpu_verification_status": gpu_status,
                "gates": gates,
                "report": str(REPORT_PATH),
            },
            indent=2,
        )
    )
    return 0 if overall_ok else 1


def cmd_mode_static() -> int:
    git_commit = current_git_commit()
    fp = compute_source_tree_fingerprint()
    static_checks = run_static_checks()
    cargo_checks = run_cargo_checks()
    gates = compute_five_gates("static", static_checks, cargo_checks, False, "SKIPPED_STATIC_MODE")

    static_ok = all(v.get("status") == "PASS" for v in static_checks.values())
    cargo_ok = all(v.get("status") == "PASS" for v in cargo_checks.values())
    gates_ok = (
        gates["reference_conformance"] == "PASS"
        and gates["figma_conformance"] in ("PASS", "PASS_WITH_HIG_SUPERSESSION")
        and gates["interaction_conformance"] == "PASS"
        and gates["accessibility_conformance"] == "PASS"
    )
    overall_ok = static_ok and cargo_ok and gates_ok

    report = {
        "schema_version": 2,
        "mode": "static",
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS" if overall_ok else "FAIL",
        "gpu_verified": False,
        "gpu_verification_status": "SKIPPED_STATIC_MODE",
        "gates": gates,
        "checks": {
            "static": static_checks,
            "cargo": cargo_checks,
        },
        "captures": [],
    }
    write_report(report)
    print(
        json.dumps(
            {
                "overall_status": report["overall_status"],
                "gpu_verification_status": "SKIPPED_STATIC_MODE",
                "gates": gates,
                "report": str(REPORT_PATH),
            },
            indent=2,
        )
    )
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

    ref_check = validate_reference_matrix()
    fig_check = validate_figma_conformance()
    gates = {
        "reference_conformance": ref_check.get("status", "FAIL"),
        "figma_conformance": fig_check.get("gate_status", "FAIL") if fig_check.get("status") == "PASS" else "FAIL",
        "visual_regression": "PASS" if gpu_verified else "UNVERIFIED_NO_GPU",
        "interaction_conformance": "PASS" if gpu_verified else "FAIL",
        "accessibility_conformance": "PASS" if gpu_verified else "FAIL",
    }
    overall_ok = (
        gpu_verified
        and gates["reference_conformance"] == "PASS"
        and gates["figma_conformance"] in ("PASS", "PASS_WITH_HIG_SUPERSESSION")
    )

    report = {
        "schema_version": 2,
        "mode": "ci-gpu-check",
        "timestamp": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS" if overall_ok else "FAIL",
        "gpu_verified": gpu_verified,
        "gpu_verification_status": gpu_status,
        "gpu_probe": gpu_probe,
        "attestation_errors": attestation_errors,
        "gates": gates,
        "checks": {},
        "captures": captures,
    }
    write_report(report)
    print(
        json.dumps(
            {
                "overall_status": report["overall_status"],
                "gpu_verification_status": gpu_status,
                "gates": gates,
                "attestation_errors": attestation_errors,
            },
            indent=2,
        )
    )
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

    gates = report.get("gates", {})
    if (
        gates.get("reference_conformance") != "PASS"
        or gates.get("figma_conformance") not in ("PASS", "PASS_WITH_HIG_SUPERSESSION")
        or gates.get("visual_regression") != "PASS"
        or gates.get("interaction_conformance") != "PASS"
        or gates.get("accessibility_conformance") != "PASS"
    ):
        print(f"ERROR: Not all 5 gates passed in verification-report.json: {gates}", file=sys.stderr)
        return 1

    captures = report.get("captures", [])
    cap_views = {c.get("view") for c in captures if isinstance(c, dict)}
    missing_views = [v for v in REQUIRED_VIEWS if v not in cap_views]
    if len(captures) < len(CAPTURE_VIEWS) or missing_views:
        print(
            f"ERROR: verification-report.json missing full {len(REQUIRED_VIEWS)}-view capture coverage (missing={missing_views})",
            file=sys.stderr,
        )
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

    for req_file in (BASELINE_MANIFEST_PATH, REFERENCE_MATRIX_PATH, FIGMA_CONFORMANCE_PATH):
        if not req_file.exists():
            print(f"ERROR: Missing required audit artifact: {req_file}", file=sys.stderr)
            return 1

    gpu_probe = probe_metal_gpu()
    attestation = {
        "schema_version": 2,
        "attested_at": dt.datetime.now(dt.timezone.utc).isoformat(),
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "verification_report_sha256": report_sha,
        "independent_review_sha256": sha256_file(REVIEW_PATH),
        "baselines_manifest_sha256": sha256_file(BASELINE_MANIFEST_PATH),
        "reference_matrix_sha256": sha256_file(REFERENCE_MATRIX_PATH),
        "figma_conformance_sha256": sha256_file(FIGMA_CONFORMANCE_PATH),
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
