#!/usr/bin/env python3
"""
Antigravity Stop hook: enforces real Metal GPU verification, independent review,
anti-tamper invariants, and bounded continuation (MAX_CONTINUATIONS = 3 + stagnation).
Always exits 0 and emits strict camelCase protojson on stdout.
"""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import Any

MAX_CONTINUATIONS = 3

REQUIRED_EVALUATOR_ROLES = (
    "visual-design-critic",
    "geometry-reviewer",
    "interaction-reviewer",
    "gpu-rendering-verifier",
    "accessibility-auditor",
)

EXPECTED_CAPTURE_VIEWS = (
    "catalog-structural-light",
    "catalog-structural-dark",
    "catalog-glass-light",
    "catalog-glass-dark",
    "catalog-inputs-light",
    "catalog-inputs-dark",
    "geometry-light",
    "geometry-dark",
    "liquid-glass-popover-light",
    "liquid-glass-popover-dark",
)

FINGERPRINT_EXCLUDED_DIRS = {"target", ".git", "__pycache__", ".pytest_cache", "node_modules"}
FINGERPRINT_EXCLUDED_FILES = {".DS_Store"}


def emit(decision: str, reason: str | None = None) -> None:
    out: dict[str, Any] = {"decision": decision}
    if reason is not None:
        out["reason"] = reason
    sys.stdout.write(json.dumps(out) + "\n")
    sys.stdout.flush()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            chunk = f.read(65536)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def current_git_commit(root: Path) -> str:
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


def compute_source_tree_fingerprint(root: Path) -> str:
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
                dirnames[:] = sorted(d for d in dirnames if d not in FINGERPRINT_EXCLUDED_DIRS)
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


def resolve_state_path(payload: dict[str, Any], repo_root: Path) -> Path:
    artifact_dir = str(payload.get("artifactDirectoryPath") or "").strip()
    if artifact_dir:
        candidate = Path(artifact_dir) / "scratch" / "gpui_glass_stop_gate_state.json"
        try:
            candidate.parent.mkdir(parents=True, exist_ok=True)
            return candidate
        except OSError:
            pass
    fallback = repo_root / ".agents" / "audit" / ".stop_gate_state.json"
    fallback.parent.mkdir(parents=True, exist_ok=True)
    return fallback


def load_state(path: Path) -> dict[str, Any]:
    if not path.exists():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except Exception:
        return {}


def save_state(path: Path, state: dict[str, Any]) -> None:
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(state, indent=2) + "\n", encoding="utf-8")
    except OSError as exc:
        print(f"[stop-quality-gate] warning: failed saving state to {path}: {exc}", file=sys.stderr)


def check_anti_tamper(repo_root: Path) -> list[str]:
    failures: list[str] = []

    hooks_json = repo_root / ".agents" / "hooks.json"
    if not hooks_json.exists():
        failures.append("Anti-tamper: .agents/hooks.json is missing")
    else:
        try:
            hj = json.loads(hooks_json.read_text(encoding="utf-8"))
            for name in ("design-quality-gate", "anti-tamper-guard"):
                if name not in hj or not isinstance(hj[name], dict):
                    failures.append(f"Anti-tamper: .agents/hooks.json missing {name}")
                elif hj[name].get("enabled") is False:
                    failures.append(f"Anti-tamper: hook {name} has been disabled")
        except Exception as exc:
            failures.append(f"Anti-tamper: .agents/hooks.json invalid JSON: {exc}")

    verify_sh = repo_root / "scripts" / "verify-design.sh"
    verify_py = repo_root / "scripts" / "verify_design.py"
    if not verify_sh.exists() or verify_sh.stat().st_size == 0:
        failures.append("Anti-tamper: scripts/verify-design.sh is missing or empty")
    if not verify_py.exists() or verify_py.stat().st_size < 2000:
        failures.append("Anti-tamper: scripts/verify_design.py is missing or stubbed")
    else:
        py_txt = verify_py.read_text(encoding="utf-8")
        if "decode_png_rgba" not in py_txt or "verification-report.json" not in py_txt:
            failures.append("Anti-tamper: scripts/verify_design.py appears stubbed")

    for test_rel in (
        "crates/liquid-glass-ui/tests/design_system_audit.rs",
        "crates/liquid-glass-engine/tests/glass_design_audit.rs",
    ):
        tp = repo_root / test_rel
        if not tp.exists():
            failures.append(f"Anti-tamper: {test_rel} missing")
        elif "#[ignore" in tp.read_text(encoding="utf-8"):
            failures.append(f"Anti-tamper: {test_rel} contains forbidden #[ignore]")

    baselines_dir = repo_root / "docs" / "screenshots" / "baselines"
    if baselines_dir.is_dir():
        pngs = sorted(baselines_dir.glob("*.png"))
        if pngs:
            manifest_path = baselines_dir / "manifest.json"
            if not manifest_path.exists():
                failures.append("Anti-tamper: baseline PNGs exist without docs/screenshots/baselines/manifest.json")
            else:
                try:
                    man = json.loads(manifest_path.read_text(encoding="utf-8"))
                    if not str(man.get("reason") or "").strip():
                        failures.append("Anti-tamper: baseline manifest.json missing reason")
                    entries = man.get("baselines", {})
                    for png in pngs:
                        key = png.stem
                        entry = entries.get(key)
                        if not isinstance(entry, dict) or entry.get("sha256") != sha256_file(png):
                            failures.append(f"Anti-tamper: baseline PNG modified without manifest update: {png.name}")
                except Exception as exc:
                    failures.append(f"Anti-tamper: invalid baseline manifest.json: {exc}")

    return failures


def check_freshness_and_review(
    repo_root: Path, git_commit: str, source_fp: str
) -> list[str]:
    failures: list[str] = []
    audit_dir = repo_root / ".agents" / "audit"
    report_path = audit_dir / "verification-report.json"
    review_path = audit_dir / "independent-review.json"

    report_sha = None
    if not report_path.exists():
        failures.append("Missing .agents/audit/verification-report.json (run ./scripts/verify-design.sh --mode full)")
    else:
        try:
            report_sha = sha256_file(report_path)
            report = json.loads(report_path.read_text(encoding="utf-8"))
            if report.get("git_commit") != git_commit:
                failures.append("verification-report.json git_commit is stale")
            if report.get("source_tree_fingerprint") != source_fp:
                failures.append("verification-report.json source_tree_fingerprint is stale")
            if report.get("overall_status") != "PASS":
                failures.append(f"verification-report.json overall_status={report.get('overall_status')} != PASS")
            if report.get("gpu_verified") is not True:
                failures.append("verification-report.json gpu_verified is not true")

            captures = report.get("captures", [])
            cap_by_view = {c.get("view"): c for c in captures if isinstance(c, dict)}
            for view in EXPECTED_CAPTURE_VIEWS:
                cap = cap_by_view.get(view)
                if not cap:
                    failures.append(f"verification-report.json missing capture view {view}")
                    continue
                cap_rel = cap.get("path")
                cap_file = (repo_root / cap_rel) if cap_rel else None
                if not cap_file or not cap_file.exists():
                    failures.append(f"Capture file missing on disk: {cap_rel}")
                elif sha256_file(cap_file) != cap.get("sha256"):
                    failures.append(f"Capture file sha256 mismatch: {cap_rel}")
                if cap.get("non_blank") is not True:
                    failures.append(f"Capture marked blank: {view}")
        except Exception as exc:
            failures.append(f"Invalid verification-report.json: {exc}")

    if not review_path.exists():
        failures.append("Missing .agents/audit/independent-review.json")
    else:
        try:
            review = json.loads(review_path.read_text(encoding="utf-8"))
            if review.get("git_commit") != git_commit:
                failures.append("independent-review.json git_commit is stale")
            if review.get("source_tree_fingerprint") != source_fp:
                failures.append("independent-review.json source_tree_fingerprint is stale")
            if report_sha and review.get("verification_report_sha256") != report_sha:
                failures.append("independent-review.json verification_report_sha256 mismatch")
            if review.get("reviewer_separated_from_implementer") is not True:
                failures.append("independent-review.json reviewer_separated_from_implementer must be true")
            if review.get("overall_verdict") != "PASS":
                failures.append(f"independent-review.json overall_verdict={review.get('overall_verdict')} != PASS")

            roles_obj = review.get("roles", {})
            if isinstance(roles_obj, list):
                role_map = {r.get("role"): r for r in roles_obj if isinstance(r, dict)}
            elif isinstance(roles_obj, dict):
                role_map = roles_obj
            else:
                role_map = {}

            for role in REQUIRED_EVALUATOR_ROLES:
                entry = role_map.get(role)
                if not isinstance(entry, dict):
                    failures.append(f"independent-review.json missing evaluator role {role}")
                elif entry.get("verdict") != "PASS":
                    failures.append(f"independent-review.json role {role} verdict != PASS")

            for finding in review.get("findings", []):
                if not isinstance(finding, dict):
                    continue
                sev = str(finding.get("severity", "")).lower()
                status = str(finding.get("status", "unresolved")).lower()
                if sev in ("critical", "major") and status != "resolved":
                    failures.append(
                        f"Unresolved {sev} finding in independent-review.json: {finding.get('component', 'unknown')}"
                    )
        except Exception as exc:
            failures.append(f"Invalid independent-review.json: {exc}")

    return failures


def evaluate_stop(payload: dict[str, Any], repo_root: Path) -> tuple[str, str | None]:
    termination_reason = payload.get("terminationReason", "")
    if termination_reason != "NO_TOOL_CALL":
        return "allow", None

    if payload.get("fullyIdle") is False:
        return "allow", None

    conversation_id = str(payload.get("conversationId") or "default")
    execution_num = int(payload.get("executionNum") or 0)
    state_path = resolve_state_path(payload, repo_root)
    all_states = load_state(state_path)
    conv_state = all_states.get(conversation_id, {})
    if not isinstance(conv_state, dict):
        conv_state = {}
    persisted_count = int(conv_state.get("count") or 0)

    if execution_num >= MAX_CONTINUATIONS or persisted_count >= MAX_CONTINUATIONS:
        print(
            f"[stop-quality-gate] MAX_CONTINUATIONS ({MAX_CONTINUATIONS}) reached for {conversation_id}; allowing stop.",
            file=sys.stderr,
        )
        return "allow", None

    git_commit = current_git_commit(repo_root)
    source_fp = compute_source_tree_fingerprint(repo_root)

    failures = check_anti_tamper(repo_root)
    failures.extend(check_freshness_and_review(repo_root, git_commit, source_fp))

    if not failures:
        if conversation_id in all_states:
            all_states.pop(conversation_id, None)
            save_state(state_path, all_states)
        return "allow", None

    if conv_state.get("lastFingerprint") == source_fp:
        print(
            f"[stop-quality-gate] stagnation detected (source_tree_fingerprint {source_fp[:12]} unchanged); allowing stop.",
            file=sys.stderr,
        )
        return "allow", None

    all_states[conversation_id] = {
        "count": persisted_count + 1,
        "lastFingerprint": source_fp,
    }
    save_state(state_path, all_states)

    summary = "; ".join(failures[:5])
    if len(failures) > 5:
        summary += f" (+{len(failures) - 5} more)"
    reason = f"Design quality gate incomplete: {summary}. Run ./scripts/verify-design.sh --mode full and complete independent review."
    return "continue", reason


def main() -> int:
    raw = sys.stdin.read().strip()
    if not raw:
        emit("allow")
        return 0
    try:
        payload = json.loads(raw)
        if not isinstance(payload, dict):
            emit("allow")
            return 0
    except Exception as exc:
        print(f"[stop-quality-gate] invalid stdin JSON: {exc}", file=sys.stderr)
        emit("allow")
        return 0

    repo_env = os.environ.get("GPUI_GLASS_REPO_ROOT")
    repo_root = Path(repo_env) if repo_env else Path(__file__).resolve().parents[2]
    decision, reason = evaluate_stop(payload, repo_root)
    emit(decision, reason)
    return 0


if __name__ == "__main__":
    sys.exit(main())
