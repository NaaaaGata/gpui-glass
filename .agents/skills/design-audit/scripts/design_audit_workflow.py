"""Antigravity Dynamic Workflow for independent Apple HIG & Reference design audits."""

import json

focus_scope = (args or {}).get("focus", "all 25 gpui-glass components")
report_path = (args or {}).get("report_path", ".agents/audit/verification-report.json")
captures_dir = (args or {}).get("captures_dir", ".agents/audit/captures")
reference_matrix_path = (args or {}).get(
    "reference_matrix_path", ".agents/audit/reference-matrix.json"
)
figma_conformance_path = (args or {}).get(
    "figma_conformance_path", ".agents/audit/figma-conformance.json"
)

FINDING_SCHEMA = {
    "type": "object",
    "properties": {
        "severity": {"type": "string", "enum": ["critical", "major", "minor"]},
        "component": {"type": "string"},
        "evidence": {"type": "string"},
        "hig_reference": {"type": "string"},
        "required_fix": {"type": "string"},
        "resolved": {"type": "boolean"},
    },
    "required": [
        "severity",
        "component",
        "evidence",
        "hig_reference",
        "required_fix",
        "resolved",
    ],
}

RESEARCH_SCHEMA = {
    "type": "object",
    "properties": {
        "evaluator": {"type": "string"},
        "verdict": {"type": "string", "enum": ["PASS", "FAIL"]},
        "inspected_artifacts": {"type": "array", "items": {"type": "string"}},
        "evidence": {"type": "array", "items": {"type": "string"}, "minItems": 1},
        "guidelines_summary": {"type": "array", "items": {"type": "string"}},
        "findings": {"type": "array", "items": FINDING_SCHEMA},
    },
    "required": [
        "evaluator",
        "verdict",
        "inspected_artifacts",
        "evidence",
        "guidelines_summary",
        "findings",
    ],
}

CRITIC_SCHEMA = {
    "type": "object",
    "properties": {
        "evaluator": {"type": "string"},
        "verdict": {"type": "string", "enum": ["PASS", "FAIL"]},
        "inspected_artifacts": {"type": "array", "items": {"type": "string"}},
        "evidence": {"type": "array", "items": {"type": "string"}, "minItems": 1},
        "findings": {"type": "array", "items": FINDING_SCHEMA},
    },
    "required": ["evaluator", "verdict", "inspected_artifacts", "evidence", "findings"],
}

CRITIC_SPECS = [
    {
        "type_name": "apple-reference-challenger",
        "role": "Apple Reference Challenger",
        "focus": (
            f"Adversarially challenge all 25 components against Apple HIG, Apple Figma "
            f"iOS and iPadOS 27 / macOS 27 (search_design_system), gpui-glass Figma "
            f"64HIs2JdmDMdPCjaqYEqLh, {reference_matrix_path}, and {figma_conformance_path}. "
            "Check actual screen contexts (catalog-structural, catalog-glass, catalog-inputs, "
            "examples/profile-editor) and <640px vs >=640px platform separation; distinguish "
            "TextInput raw vs GroupedInlineInput vs StandaloneInput vs SearchField vs SecureInput "
            "vs MultilineInput. Hunt Web UI, Material Design, and legacy iOS contamination, and "
            "verify scripts/test_harness_detection.py + reference_conformance_probes. "
            "Cite concrete Apple HIG URLs, assetId/nodeIds, file:line, or PNG sha256."
        ),
    },
    {
        "type_name": "visual-design-critic",
        "role": "Visual Design Critic",
        "focus": (
            f"Inspect {report_path} and ALL 16 PNG captures in {captures_dir}/ "
            "(10 gallery desktop Light & Dark + 2 gallery mobile views + 4 profile-editor "
            "desktop & mobile Light/Dark views) via read_file. Check Apple HIG clean-room hierarchy, "
            "flat tonal separation, no boxed inputs inside FormSection, Liquid Glass "
            "restraint, nested shadow removal, and CJK typography."
        ),
    },
    {
        "type_name": "geometry-reviewer",
        "role": "Geometry Reviewer",
        "focus": (
            "Inspect crates/liquid-glass-geometry/src/ and component geometry usage. "
            "Verify CornerSmoothing::APPLE_CONTINUOUS=0.65, SQUIRCLE=1.0, concentric "
            "r_inner = max(0, r_outer - padding), CornerRadii::clamped_to, Capsule/Circle, "
            "and run read-only geometry tests."
        ),
    },
    {
        "type_name": "interaction-reviewer",
        "role": "Interaction & IME Reviewer",
        "focus": (
            "Inspect interactive components, disabled() callback suppression and CursorStyle::Arrow, "
            "<640px FormLayout::Stacked + centered NavigationHeader + CaretOnly vs >=640px "
            "FormLayout::Horizontal + DesktopAccessible, TextInputState Japanese UTF-8/IME "
            "invariants, and Geometry-only feature isolation."
        ),
    },
    {
        "type_name": "gpu-rendering-verifier",
        "role": "GPU Rendering Verifier",
        "focus": (
            f"Verify {report_path} freshness (git_commit, source_tree_fingerprint, "
            "gpu_verified==true, VERIFIED_METAL_GPU, all 5 independent gates PASS/PASS_WITH_HIG_SUPERSESSION), "
            "open all 16 capture PNGs via read_file, check sha256/non_blank/diff_percent, "
            "shaders, and anti-tamper hook integrity."
        ),
    },
    {
        "type_name": "accessibility-auditor",
        "role": "Accessibility Auditor",
        "focus": (
            "Audit WCAG 2.1 AA contrast (>=4.5:1 normal text, >=7.0:1 primary text, "
            ">=3.0:1 large text & focus rings), platform-separated hit targets (>=44px on "
            "<640px iOS/iPadOS vs >=28px compact / >=36px regular on >=640px macOS), focus "
            "rings, non-color indicators, and run design_system_audit tests."
        ),
    },
]

state = {"research": None}


async def run_stage(stage_name):
    if stage_name == "research":
        phase("Research")
        log(f"Starting Apple HIG & Figma MCP clean-room research for: {focus_scope}")
        res = await agent(
            prompt=(
                f"Research official Apple Human Interface Guidelines (clean-room only, zero "
                f"proprietary Apple assets) and Apple Figma Community metadata (iOS and iPadOS 27, "
                f"macOS 27) plus gpui-glass Figma 64HIs2JdmDMdPCjaqYEqLh for scope: {focus_scope}. "
                f"Cross-check .agents/skills/design-audit/references/{{apple-hig-checklist,"
                f"platform-rules-ios-vs-macos,apple-reference-matrix}}.md and actual Rust source "
                f"files via read_file. Return non-empty evidence."
            ),
            schema=RESEARCH_SCHEMA,
            role="Apple HIG Researcher",
            type_name="apple-design-researcher",
        )
        state["research"] = res
        log(f"Research verdict={res.get('verdict')} findings={len(res.get('findings', []))}")
        return res

    if stage_name == "critique":
        phase("Independent Critique")
        research_ctx = json.dumps(state.get("research") or {}, ensure_ascii=False)
        log("Running 6 independent evaluators in parallel")
        results = await parallel(
            CRITIC_SPECS,
            lambda spec: agent(
                prompt=(
                    f"Independent Design Audit ({spec['role']})\n"
                    f"Target scope: {focus_scope}\n"
                    f"Evidence instructions: NEVER rely on implementer self-reports. "
                    f"Evaluate strictly from source code, {report_path}, {reference_matrix_path}, "
                    f"{figma_conformance_path}, and actual PNGs opened via read_file. "
                    f"Include a non-empty top-level evidence array.\n"
                    f"Task: {spec['focus']}\n"
                    f"Phase 1 HIG context: {research_ctx}"
                ),
                schema=CRITIC_SCHEMA,
                role=spec["role"],
                type_name=spec["type_name"],
            ),
        )
        return results

    raise ValueError(f"Unknown stage: {stage_name}")


research_result, critique_results = await pipeline(["research", "critique"], run_stage)

phase("Aggregate Verdict")

blocking_findings = []
evaluators = {}

for res in critique_results:
    name = res.get("evaluator", "unknown")
    verdict = res.get("verdict", "FAIL")
    evidence = res.get("evidence") or []
    has_evidence = isinstance(evidence, list) and any(
        isinstance(item, str) and item.strip() for item in evidence
    )
    unresolved_blocking = [
        f
        for f in res.get("findings", [])
        if not f.get("resolved", False) and f.get("severity") in ("critical", "major")
    ]
    if unresolved_blocking or verdict != "PASS" or not has_evidence:
        evaluators[name] = "FAIL"
        blocking_findings.extend(unresolved_blocking)
        if not has_evidence:
            blocking_findings.append(
                {
                    "severity": "major",
                    "component": name,
                    "evidence": "Missing non-empty top-level evidence array in evaluator output",
                    "hig_reference": "Evidence-Schema Requirement",
                    "required_fix": "Provide concrete Apple HIG URLs, assetId/nodeIds, file:line, or PNG sha256 evidence.",
                    "resolved": False,
                }
            )
    else:
        evaluators[name] = "PASS"

research_evidence = research_result.get("evidence") or []
research_has_evidence = isinstance(research_evidence, list) and any(
    isinstance(item, str) and item.strip() for item in research_evidence
)
research_blocking = [
    f
    for f in research_result.get("findings", [])
    if not f.get("resolved", False) and f.get("severity") in ("critical", "major")
]
blocking_findings.extend(research_blocking)

expected_evaluators = {spec["type_name"] for spec in CRITIC_SPECS}
overall_verdict = (
    "PASS"
    if (
        research_result.get("verdict") == "PASS"
        and research_has_evidence
        and set(evaluators.keys()) == expected_evaluators
        and all(v == "PASS" for v in evaluators.values())
        and not blocking_findings
    )
    else "FAIL"
)

summary = {
    "overall_verdict": overall_verdict,
    "reviewer_separated_from_implementer": True,
    "evaluators": evaluators,
    "blocking_count": len(blocking_findings),
    "blocking_findings": blocking_findings,
}

log(f"Aggregate design audit verdict: {overall_verdict} (blocking={len(blocking_findings)})")
print(json.dumps(summary, indent=2, ensure_ascii=False))
