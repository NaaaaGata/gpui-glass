#!/usr/bin/env python3
"""
Antigravity Stop hook: enforces real Metal GPU verification, 5 separated quality
gates, 6-role independent review with non-empty evidence, reference-matrix &
figma-conformance binding, anti-tamper invariants, and bounded continuation
(MAX_CONTINUATIONS = 3 + stagnation).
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
    "catalog-structural-mobile-light",
    "catalog-inputs-mobile-light",
    "profile-editor-light",
    "profile-editor-dark",
    "profile-editor-mobile-light",
    "profile-editor-mobile-dark",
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


def is_valid_commit_ref(
    root: Path, recorded_commit: str | None, expected_git_commit: str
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

    stop_hook_py = repo_root / ".agents" / "hooks" / "stop-quality-gate.py"
    pretool_hook_py = repo_root / ".agents" / "hooks" / "pretool-anti-tamper.py"
    if not stop_hook_py.exists() or stop_hook_py.stat().st_size < 1000:
        failures.append("Anti-tamper: .agents/hooks/stop-quality-gate.py missing or stubbed")
    if not pretool_hook_py.exists() or pretool_hook_py.stat().st_size < 500:
        failures.append("Anti-tamper: .agents/hooks/pretool-anti-tamper.py missing or stubbed")

    verify_sh = repo_root / "scripts" / "verify-design.sh"
    verify_py = repo_root / "scripts" / "verify_design.py"
    det_py = repo_root / "scripts" / "test_harness_detection.py"
    if not verify_sh.exists() or verify_sh.stat().st_size == 0:
        failures.append("Anti-tamper: scripts/verify-design.sh is missing or empty")
    if not verify_py.exists() or verify_py.stat().st_size < 2000:
        failures.append("Anti-tamper: scripts/verify_design.py is missing or stubbed")
    else:
        py_txt = verify_py.read_text(encoding="utf-8")
        if "decode_png_rgba" not in py_txt or "verification-report.json" not in py_txt:
            failures.append("Anti-tamper: scripts/verify_design.py appears stubbed")
    if not det_py.exists() or det_py.stat().st_size < 500:
        failures.append("Anti-tamper: scripts/test_harness_detection.py is missing or stubbed")

    challenger_md = repo_root / ".agents" / "agents" / "apple-reference-challenger.md"
    if not challenger_md.exists() or challenger_md.stat().st_size < 200:
        failures.append("Anti-tamper: .agents/agents/apple-reference-challenger.md is missing or stubbed")

    for test_rel in (
        "crates/liquid-glass-ui/tests/design_system_audit.rs",
        "crates/liquid-glass-ui/tests/reference_conformance_probes.rs",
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


def check_freshness_and_review(
    repo_root: Path, git_commit: str, source_fp: str
) -> list[str]:
    failures: list[str] = []
    audit_dir = repo_root / ".agents" / "audit"
    report_path = audit_dir / "verification-report.json"
    review_path = audit_dir / "independent-review.json"
    ref_matrix_path = audit_dir / "reference-matrix.json"
    figma_conf_path = audit_dir / "figma-conformance.json"

    ref_matrix_sha = None
    if not ref_matrix_path.exists():
        failures.append("Missing .agents/audit/reference-matrix.json")
    else:
        try:
            ref_matrix_sha = sha256_file(ref_matrix_path)
            rm = json.loads(ref_matrix_path.read_text(encoding="utf-8"))
            comps = rm.get("components")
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
            missing_comps = [c for c in ALL_25_COMPONENTS if c not in comp_map]
            if missing_comps:
                failures.append(f"reference-matrix.json missing components: {missing_comps[:5]}")
        except Exception as exc:
            failures.append(f"Invalid reference-matrix.json: {exc}")

    figma_conf_sha = None
    if not figma_conf_path.exists():
        failures.append("Missing .agents/audit/figma-conformance.json")
    else:
        try:
            figma_conf_sha = sha256_file(figma_conf_path)
            fc = json.loads(figma_conf_path.read_text(encoding="utf-8"))
            fk = fc.get("file_key") or fc.get("fileKey")
            if fk != REQUIRED_FIGMA_FILE_KEY:
                failures.append(f"figma-conformance.json file_key={fk!r} != {REQUIRED_FIGMA_FILE_KEY!r}")
            nodes = fc.get("inspected_node_ids") or fc.get("inspected_nodes") or fc.get("nodes") or []
            if not isinstance(nodes, list) or len(nodes) == 0:
                failures.append("figma-conformance.json missing non-empty inspected node IDs")
            fc_drifts = (
                fc.get("superseded_drifts")
                or fc.get("hig_supersessions")
                or fc.get("drift_reasons")
                or []
            )
            fc_status = str(fc.get("status") or "").upper()
            if fc_status not in ("PASS", "PASS_WITH_HIG_SUPERSESSION"):
                failures.append(f"figma-conformance.json status={fc_status!r} invalid")
            elif fc_status == "PASS" and isinstance(fc_drifts, list) and len(fc_drifts) > 0:
                failures.append("figma-conformance.json status='PASS' requires empty superseded_drifts")
            elif fc_status == "PASS_WITH_HIG_SUPERSESSION" and not fc_drifts:
                failures.append("figma-conformance.json PASS_WITH_HIG_SUPERSESSION requires non-empty superseded_drifts")
        except Exception as exc:
            failures.append(f"Invalid figma-conformance.json: {exc}")

    report_sha = None
    if not report_path.exists():
        failures.append("Missing .agents/audit/verification-report.json (run ./scripts/verify-design.sh --mode full)")
    else:
        try:
            report_sha = sha256_file(report_path)
            report = json.loads(report_path.read_text(encoding="utf-8"))
            if not is_valid_commit_ref(repo_root, report.get("git_commit"), git_commit):
                failures.append("verification-report.json git_commit is stale")
            if report.get("source_tree_fingerprint") != source_fp:
                failures.append("verification-report.json source_tree_fingerprint is stale")
            if report.get("overall_status") != "PASS":
                failures.append(f"verification-report.json overall_status={report.get('overall_status')} != PASS")
            if report.get("gpu_verified") is not True:
                failures.append("verification-report.json gpu_verified is not true")

            gates = report.get("gates")
            if not isinstance(gates, dict):
                failures.append("verification-report.json missing 5 separated gates object")
            else:
                for g_name in (
                    "reference_conformance",
                    "visual_regression",
                    "interaction_conformance",
                    "accessibility_conformance",
                ):
                    if gates.get(g_name) != "PASS":
                        failures.append(f"verification-report.json gate {g_name}={gates.get(g_name)} != PASS")
                if gates.get("figma_conformance") not in ("PASS", "PASS_WITH_HIG_SUPERSESSION"):
                    failures.append(f"verification-report.json gate figma_conformance={gates.get('figma_conformance')} invalid")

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
            if not is_valid_commit_ref(repo_root, review.get("git_commit"), git_commit):
                failures.append("independent-review.json git_commit is stale")
            if review.get("source_tree_fingerprint") != source_fp:
                failures.append("independent-review.json source_tree_fingerprint is stale")
            if report_sha and review.get("verification_report_sha256") != report_sha:
                failures.append("independent-review.json verification_report_sha256 mismatch")
            if ref_matrix_sha and review.get("reference_matrix_sha256") != ref_matrix_sha:
                failures.append("independent-review.json reference_matrix_sha256 mismatch")
            if figma_conf_sha and review.get("figma_conformance_sha256") != figma_conf_sha:
                failures.append("independent-review.json figma_conformance_sha256 mismatch")
            if review.get("reviewer_separated_from_implementer") is not True:
                failures.append("independent-review.json reviewer_separated_from_implementer must be true")
            if review.get("overall_verdict") != "PASS":
                failures.append(f"independent-review.json overall_verdict={review.get('overall_verdict')} != PASS")

            role_map = _extract_role_map(review)
            for role in REQUIRED_EVALUATOR_ROLES:
                entry = role_map.get(role)
                if not isinstance(entry, dict):
                    failures.append(f"independent-review.json missing evaluator role {role}")
                    continue
                if entry.get("verdict") != "PASS":
                    failures.append(f"independent-review.json role {role} verdict != PASS")
                ev = entry.get("evidence")
                if not isinstance(ev, list) or len(ev) == 0:
                    failures.append(f"independent-review.json role {role} missing non-empty evidence array")

            for finding in review.get("findings", []):
                if not isinstance(finding, dict):
                    continue
                sev = str(finding.get("severity", "")).lower()
                status = str(finding.get("status", "unresolved")).lower()
                resolved_flag = finding.get("resolved")
                is_resolved = status == "resolved" or resolved_flag is True
                if sev in ("critical", "major") and not is_resolved:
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
