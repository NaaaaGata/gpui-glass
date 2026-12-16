#!/usr/bin/env python3
"""
Unit tests for Antigravity hooks (.agents/hooks/pretool-anti-tamper.py and
.agents/hooks/stop-quality-gate.py) and .agents/hooks.json schema validation.
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HOOKS_DIR = Path(__file__).resolve().parent
AGENTS_DIR = HOOKS_DIR.parent
REPO_ROOT = AGENTS_DIR.parent


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, str(path))
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


pretool = load_module("pretool_anti_tamper", HOOKS_DIR / "pretool-anti-tamper.py")
stop_gate = load_module("stop_quality_gate", HOOKS_DIR / "stop-quality-gate.py")


def run_hook_subprocess(script: Path, payload: dict, env_extra: dict[str, str] | None = None) -> tuple[int, dict, str]:
    env = os.environ.copy()
    if env_extra:
        env.update(env_extra)
    proc = subprocess.run(
        [sys.executable, str(script)],
        input=json.dumps(payload),
        text=True,
        capture_output=True,
        env=env,
        check=False,
    )
    return proc.returncode, json.loads(proc.stdout.strip()), proc.stderr


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def build_valid_repo_fixture(root: Path) -> tuple[str, str]:
    """Creates a minimal valid git repo layout with all required harness/audit artifacts."""
    for rel in (
        "crates/liquid-glass-ui/tests",
        "crates/liquid-glass-engine/tests",
        "apps/gallery/src",
        "examples/profile-editor/src",
        "scripts",
        ".agents/rules",
        ".agents/skills/design-audit",
        ".agents/agents",
        ".agents/hooks",
        ".agents/audit/captures",
        "docs/screenshots/baselines",
    ):
        (root / rel).mkdir(parents=True, exist_ok=True)

    (root / ".agents" / "hooks.json").write_text(
        (AGENTS_DIR / "hooks.json").read_text(encoding="utf-8"), encoding="utf-8"
    )
    (root / "scripts" / "verify-design.sh").write_text("#!/usr/bin/env bash\npython3 scripts/verify_design.py \"$@\"\n", encoding="utf-8")
    (root / "scripts" / "verify_design.py").write_text(
        "# decode_png_rgba verification-report.json\n" + ("x = 1\n" * 400),
        encoding="utf-8",
    )
    (root / "crates/liquid-glass-ui/tests/design_system_audit.rs").write_text("#[test]\nfn ok() {}\n", encoding="utf-8")
    (root / "crates/liquid-glass-engine/tests/glass_design_audit.rs").write_text("#[test]\nfn ok() {}\n", encoding="utf-8")

    # Baseline PNGs + manifest
    manifest_entries = {}
    for view in stop_gate.EXPECTED_CAPTURE_VIEWS:
        png_bytes = b"\x89PNG\r\n\x1a\n" + view.encode("utf-8")
        (root / "docs/screenshots/baselines" / f"{view}.png").write_bytes(png_bytes)
        manifest_entries[view] = {
            "path": f"docs/screenshots/baselines/{view}.png",
            "sha256": sha256_bytes(png_bytes),
            "width": 100,
            "height": 100,
        }
    (root / "docs/screenshots/baselines/manifest.json").write_text(
        json.dumps({"reason": "initial test baseline", "baselines": manifest_entries}),
        encoding="utf-8",
    )

    subprocess.run(["git", "init"], cwd=root, capture_output=True, check=True)
    subprocess.run(["git", "config", "user.email", "test@example.com"], cwd=root, capture_output=True, check=True)
    subprocess.run(["git", "config", "user.name", "Tester"], cwd=root, capture_output=True, check=True)
    subprocess.run(["git", "add", "."], cwd=root, capture_output=True, check=True)
    subprocess.run(["git", "commit", "-m", "init"], cwd=root, capture_output=True, check=True)

    git_commit = stop_gate.current_git_commit(root)
    fp = stop_gate.compute_source_tree_fingerprint(root)

    captures = []
    for view in stop_gate.EXPECTED_CAPTURE_VIEWS:
        cap_path = root / ".agents/audit/captures" / f"{view}.png"
        cap_bytes = b"\x89PNG\r\n\x1a\n" + view.encode("utf-8")
        cap_path.write_bytes(cap_bytes)
        captures.append(
            {
                "view": view,
                "path": f".agents/audit/captures/{view}.png",
                "sha256": sha256_bytes(cap_bytes),
                "width": 100,
                "height": 100,
                "non_blank": True,
            }
        )

    report = {
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "overall_status": "PASS",
        "gpu_verified": True,
        "captures": captures,
    }
    report_path = root / ".agents/audit/verification-report.json"
    report_path.write_text(json.dumps(report, indent=2), encoding="utf-8")
    report_sha = stop_gate.sha256_file(report_path)

    roles = {role: {"verdict": "PASS"} for role in stop_gate.REQUIRED_EVALUATOR_ROLES}
    review = {
        "git_commit": git_commit,
        "source_tree_fingerprint": fp,
        "verification_report_sha256": report_sha,
        "reviewer_separated_from_implementer": True,
        "overall_verdict": "PASS",
        "roles": roles,
        "findings": [{"severity": "minor", "component": "Demo", "status": "resolved"}],
    }
    (root / ".agents/audit/independent-review.json").write_text(
        json.dumps(review, indent=2), encoding="utf-8"
    )
    return git_commit, fp


class TestHooksSchema(unittest.TestCase):
    def test_hooks_json_schema(self):
        data = json.loads((AGENTS_DIR / "hooks.json").read_text(encoding="utf-8"))
        self.assertIn("design-quality-gate", data)
        self.assertIn("anti-tamper-guard", data)
        stop_list = data["design-quality-gate"]["Stop"]
        self.assertIsInstance(stop_list, list)
        self.assertEqual(stop_list[0]["command"], "python3 ./hooks/stop-quality-gate.py")
        pre_list = data["anti-tamper-guard"]["PreToolUse"]
        self.assertEqual(pre_list[0]["matcher"], "run_command|write_file|edit_file")
        self.assertEqual(pre_list[0]["hooks"][0]["command"], "python3 ./hooks/pretool-anti-tamper.py")


class TestPreToolAntiTamper(unittest.TestCase):
    def test_denies_forbidden_repo_paths_and_commands(self):
        for tool in ("write_file", "edit_file"):
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "pretool-anti-tamper.py",
                {"toolCall": {"name": tool, "args": {"Path": "/Users/x/meishi-service-obsidian/foo.rs"}}},
            )
            self.assertEqual(rc, 0)
            self.assertEqual(out["decision"], "deny")

        rc, out, _ = run_hook_subprocess(
            HOOKS_DIR / "pretool-anti-tamper.py",
            {"toolCall": {"name": "run_command", "args": {"CommandLine": "ls /tmp/meishi-service-obsidian"}}},
        )
        self.assertEqual(rc, 0)
        self.assertEqual(out["decision"], "deny")

    def test_denies_git_bypass_and_force_push(self):
        for cmd in ("git commit --no-verify -m x", "git commit -n -m x", "git push --force origin main", "git push -f"):
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "pretool-anti-tamper.py",
                {"toolCall": {"name": "run_command", "args": {"CommandLine": cmd}}},
            )
            self.assertEqual(rc, 0)
            self.assertEqual(out["decision"], "deny", f"Expected deny for: {cmd}")

    def test_denies_hook_and_script_tampering(self):
        rc, out, _ = run_hook_subprocess(
            HOOKS_DIR / "pretool-anti-tamper.py",
            {
                "toolCall": {
                    "name": "edit_file",
                    "args": {
                        "Path": ".agents/hooks.json",
                        "Target": "\"Stop\": [",
                        "Replacement": "\"enabled\": false, \"Stop\": [",
                    },
                }
            },
        )
        self.assertEqual(out["decision"], "deny")

        rc, out, _ = run_hook_subprocess(
            HOOKS_DIR / "pretool-anti-tamper.py",
            {"toolCall": {"name": "run_command", "args": {"CommandLine": "rm -f scripts/verify-design.sh"}}},
        )
        self.assertEqual(out["decision"], "deny")

    def test_asks_for_baseline_png_and_update_baselines(self):
        rc, out, _ = run_hook_subprocess(
            HOOKS_DIR / "pretool-anti-tamper.py",
            {"toolCall": {"name": "write_file", "args": {"Path": "docs/screenshots/baselines/catalog-glass-light.png", "Content": "x"}}},
        )
        self.assertEqual(out["decision"], "ask")

        rc, out, _ = run_hook_subprocess(
            HOOKS_DIR / "pretool-anti-tamper.py",
            {"toolCall": {"name": "run_command", "args": {"CommandLine": "./scripts/verify-design.sh --update-baselines --reason test"}}},
        )
        self.assertEqual(out["decision"], "ask")

    def test_allows_normal_operations(self):
        rc, out, _ = run_hook_subprocess(
            HOOKS_DIR / "pretool-anti-tamper.py",
            {"toolCall": {"name": "run_command", "args": {"CommandLine": "cargo test --workspace"}}},
        )
        self.assertEqual(rc, 0)
        self.assertEqual(out["decision"], "allow")


class TestStopQualityGate(unittest.TestCase):
    def test_allows_non_no_tool_call_and_not_idle(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            for reason in ("USER_CANCELED", "ERROR", "MAX_INVOCATIONS"):
                rc, out, _ = run_hook_subprocess(
                    HOOKS_DIR / "stop-quality-gate.py",
                    {"terminationReason": reason, "fullyIdle": True, "conversationId": "c1", "executionNum": 0},
                    {"GPUI_GLASS_REPO_ROOT": str(root)},
                )
                self.assertEqual(rc, 0)
                self.assertEqual(out["decision"], "allow")

            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {"terminationReason": "NO_TOOL_CALL", "fullyIdle": False, "conversationId": "c1", "executionNum": 0},
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(out["decision"], "allow")

    def test_passes_when_all_artifacts_fresh_and_valid(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            art = root / "artifacts"
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {
                    "terminationReason": "NO_TOOL_CALL",
                    "fullyIdle": True,
                    "conversationId": "conv-pass",
                    "executionNum": 0,
                    "artifactDirectoryPath": str(art),
                },
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(rc, 0)
            self.assertEqual(out["decision"], "allow")

    def test_continues_on_missing_or_stale_report_or_tamper(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            art = root / "artifacts"

            # Add #[ignore] anti-tamper breach
            tp = root / "crates/liquid-glass-ui/tests/design_system_audit.rs"
            tp.write_text("#[ignore]\n#[test]\nfn ok() {}\n", encoding="utf-8")
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {
                    "terminationReason": "NO_TOOL_CALL",
                    "fullyIdle": True,
                    "conversationId": "conv-tamper",
                    "executionNum": 0,
                    "artifactDirectoryPath": str(art),
                },
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(rc, 0)
            self.assertEqual(out["decision"], "continue")
            self.assertIn("ignore", out["reason"].lower())

    def test_detects_disabled_hooks_stubbed_verify_and_tampered_baselines(self):
        # Disabled hook
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            hj = json.loads((root / ".agents/hooks.json").read_text(encoding="utf-8"))
            hj["anti-tamper-guard"]["enabled"] = False
            (root / ".agents/hooks.json").write_text(json.dumps(hj), encoding="utf-8")
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {"terminationReason": "NO_TOOL_CALL", "fullyIdle": True, "conversationId": "c-dis", "executionNum": 0},
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(rc, 0)
            self.assertEqual(out["decision"], "continue")
            self.assertIn("disabled", out["reason"].lower())

        # Stubbed verify_design.py
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            (root / "scripts/verify_design.py").write_text("print('stub')\n", encoding="utf-8")
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {"terminationReason": "NO_TOOL_CALL", "fullyIdle": True, "conversationId": "c-stub", "executionNum": 0},
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(out["decision"], "continue")
            self.assertIn("stub", out["reason"].lower())

        # Tampered baseline PNG without manifest update
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            (root / "docs/screenshots/baselines/geometry-light.png").write_bytes(b"\x89PNGtampered")
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {"terminationReason": "NO_TOOL_CALL", "fullyIdle": True, "conversationId": "c-base", "executionNum": 0},
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(out["decision"], "continue")
            self.assertIn("baseline", out["reason"].lower())

    def test_detects_gpu_unverified_and_invalid_independent_review(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            rep_path = root / ".agents/audit/verification-report.json"
            rep = json.loads(rep_path.read_text(encoding="utf-8"))
            rep["gpu_verified"] = False
            rep_path.write_text(json.dumps(rep), encoding="utf-8")
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {"terminationReason": "NO_TOOL_CALL", "fullyIdle": True, "conversationId": "c-nogpu", "executionNum": 0},
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(out["decision"], "continue")
            self.assertIn("gpu_verified", out["reason"])

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            rev_path = root / ".agents/audit/independent-review.json"
            rev = json.loads(rev_path.read_text(encoding="utf-8"))
            rev["reviewer_separated_from_implementer"] = False
            rev["findings"] = [{"severity": "major", "component": "Slider", "status": "unresolved"}]
            rev_path.write_text(json.dumps(rev), encoding="utf-8")
            rc, out, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {"terminationReason": "NO_TOOL_CALL", "fullyIdle": True, "conversationId": "c-rev", "executionNum": 0},
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(out["decision"], "continue")
            self.assertIn("reviewer_separated_from_implementer", out["reason"])
            self.assertTrue((root / ".agents/audit/.stop_gate_state.json").exists())

    def test_stagnation_detection_allows_on_second_identical_fingerprint(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            (root / ".agents/audit/verification-report.json").unlink()
            art = root / "artifacts"
            payload = {
                "terminationReason": "NO_TOOL_CALL",
                "fullyIdle": True,
                "conversationId": "conv-stag",
                "executionNum": 0,
                "artifactDirectoryPath": str(art),
            }
            rc1, out1, _ = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                payload,
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(out1["decision"], "continue")

            payload["executionNum"] = 1
            rc2, out2, err2 = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                payload,
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(rc2, 0)
            self.assertEqual(out2["decision"], "allow")
            self.assertIn("stagnation", err2.lower())

    def test_max_continuations_caps_at_3(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            build_valid_repo_fixture(root)
            (root / ".agents/audit/independent-review.json").unlink()
            art = root / "artifacts"

            for idx in range(3):
                # Change a tracked file each time so stagnation doesn't fire before MAX_CONTINUATIONS
                (root / f"crates/liquid-glass-ui/tests/extra_{idx}.rs").write_text(f"// {idx}\n", encoding="utf-8")
                rc, out, _ = run_hook_subprocess(
                    HOOKS_DIR / "stop-quality-gate.py",
                    {
                        "terminationReason": "NO_TOOL_CALL",
                        "fullyIdle": True,
                        "conversationId": "conv-max",
                        "executionNum": idx,
                        "artifactDirectoryPath": str(art),
                    },
                    {"GPUI_GLASS_REPO_ROOT": str(root)},
                )
                self.assertEqual(out["decision"], "continue")

            (root / "crates/liquid-glass-ui/tests/extra_3.rs").write_text("// 3\n", encoding="utf-8")
            rc, out, err = run_hook_subprocess(
                HOOKS_DIR / "stop-quality-gate.py",
                {
                    "terminationReason": "NO_TOOL_CALL",
                    "fullyIdle": True,
                    "conversationId": "conv-max",
                    "executionNum": 3,
                    "artifactDirectoryPath": str(art),
                },
                {"GPUI_GLASS_REPO_ROOT": str(root)},
            )
            self.assertEqual(rc, 0)
            self.assertEqual(out["decision"], "allow")
            self.assertIn("MAX_CONTINUATIONS", err)


if __name__ == "__main__":
    runner = unittest.TextTestRunner(verbosity=2)
    result = runner.run(unittest.defaultTestLoader.loadTestsFromModule(sys.modules[__name__]))
    print(
        f"SUMMARY: run={result.testsRun} failures={len(result.failures)} errors={len(result.errors)} skipped={len(result.skipped)}"
    )
    sys.exit(0 if result.wasSuccessful() else 1)
