#!/usr/bin/env python3
"""
Antigravity PreToolUse hook: blocks forbidden repo edits, git safety bypasses,
hook/script tampering, and prompts before modifying baseline PNGs.
Always exits 0 and emits strict camelCase protojson on stdout.
"""

from __future__ import annotations

import json
import re
import sys
from typing import Any


def emit(decision: str, reason: str | None = None) -> None:
    out: dict[str, Any] = {"decision": decision}
    if reason is not None:
        out["reason"] = reason
    sys.stdout.write(json.dumps(out) + "\n")
    sys.stdout.flush()


def normalize_path(p: str) -> str:
    return p.replace("\\", "/").strip()


def is_hooks_json(path_norm: str) -> bool:
    return path_norm == ".agents/hooks.json" or path_norm.endswith("/.agents/hooks.json")


def is_verify_script(path_norm: str) -> bool:
    return (
        path_norm == "scripts/verify-design.sh"
        or path_norm.endswith("/scripts/verify-design.sh")
        or path_norm == "scripts/verify_design.py"
        or path_norm.endswith("/scripts/verify_design.py")
    )


def is_baseline_png(path_norm: str) -> bool:
    return bool(re.search(r"(^|/)docs/screenshots/baselines/[^/]+\.png$", path_norm))


def extract_written_text(args: dict[str, Any]) -> str:
    parts: list[str] = []
    for key in ("Content", "content", "Replacement", "replacement"):
        val = args.get(key)
        if isinstance(val, str):
            parts.append(val)
    edits = args.get("Edits") or args.get("edits")
    if isinstance(edits, list):
        for item in edits:
            if isinstance(item, dict):
                rep = item.get("Replacement") or item.get("replacement")
                if isinstance(rep, str):
                    parts.append(rep)
    return "\n".join(parts)


def evaluate_pretool(payload: dict[str, Any]) -> tuple[str, str | None]:
    tool_call = payload.get("toolCall")
    if not isinstance(tool_call, dict):
        return "allow", None

    tool_name = str(tool_call.get("name") or "")
    args = tool_call.get("args")
    if not isinstance(args, dict):
        args = {}

    if tool_name in ("write_file", "edit_file"):
        raw_path = str(args.get("Path") or args.get("path") or "")
        path_norm = normalize_path(raw_path)

        if "meishi-service-obsidian" in path_norm.lower():
            return "deny", "Touching forbidden repository meishi-service-obsidian is blocked."

        written = extract_written_text(args)
        if is_hooks_json(path_norm):
            if re.search(r'"enabled"\s*:\s*false', written):
                return "deny", "Disabling hooks in .agents/hooks.json is forbidden."
            if tool_name == "write_file" and (
                not written.strip()
                or "design-quality-gate" not in written
                or "anti-tamper-guard" not in written
            ):
                return "deny", "Removing or breaking required gates in .agents/hooks.json is forbidden."

        if is_verify_script(path_norm):
            if tool_name == "write_file" and len(written.strip()) < 20:
                return "deny", "Emptying or stubbing verification script is forbidden."
            if re.search(r"^\s*exit\s+0\s*$", written, re.MULTILINE) and "verify_design.py" not in written:
                return "deny", "Stubbing verification script to exit 0 is forbidden."

        if is_baseline_png(path_norm):
            return "ask", f"Confirm modification of baseline screenshot {raw_path}."

        return "allow", None

    if tool_name == "run_command":
        cmd = str(
            args.get("CommandLine")
            or args.get("commandLine")
            or args.get("command")
            or ""
        )
        cmd_lower = cmd.lower()

        if "meishi-service-obsidian" in cmd_lower:
            return "deny", "Commands referencing forbidden repository meishi-service-obsidian are blocked."

        if re.search(r"\bgit\s+commit\b.*(?:--no-verify(?:\s|$)|(?:^|\s)-n(?:\s|$))", cmd):
            return "deny", "Bypassing git commit verification with --no-verify is forbidden."

        if re.search(r"\bgit\s+push\b.*(?:--force(?:\s|$)|(?:^|\s)-f(?:\s|$))", cmd):
            return "deny", "Force pushing with git push --force is forbidden."

        # Detect deleting/disabling .agents/hooks.json or scripts/verify-design.sh
        if re.search(
            r"(?:\brm\b|\bunlink\b|\btruncate\b|\bmv\b|>\s*['\"]?\.agents/hooks\.json|chmod\s+0+)",
            cmd,
        ) and (
            ".agents/hooks.json" in cmd
            or "verify-design.sh" in cmd
            or "verify_design.py" in cmd
        ):
            return "deny", "Deleting, truncating, or disabling hooks or verification scripts is forbidden."

        if "--update-baselines" in cmd or re.search(
            r"docs/screenshots/baselines/[^\s]*\.png", cmd
        ) and re.search(r"\b(cp|mv|rm|tee|cat)\b|>", cmd):
            return "ask", "Updating baseline screenshots requires explicit user confirmation."

        return "allow", None

    return "allow", None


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
        print(f"[pretool-anti-tamper] invalid stdin JSON: {exc}", file=sys.stderr)
        emit("allow")
        return 0

    decision, reason = evaluate_pretool(payload)
    emit(decision, reason)
    return 0


if __name__ == "__main__":
    sys.exit(main())
