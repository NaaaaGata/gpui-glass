---
name: design-audit
description: >-
  Audits, verifies, and fixes Apple HIG visual quality, iOS/iPadOS 27 vs
  macOS 27 reference conformance, Figma conformance, continuous corner
  geometry, Liquid Glass optics, Japanese CJK/IME, and WCAG 2.1 AA across all
  25 gpui-glass components using real Metal GPU captures and 6 independent
  evaluators. Use when reviewing UI components, running design verification, or
  fixing visual/accessibility/reference regressions. Don't use for unrelated
  host app business logic such as meishi service.
---

# `design-audit` Runbook

Run an end-to-end, evidence-backed Apple HIG, Figma reference, and rendering audit across `gpui-glass` without relying on implementer self-reports.

## References & Automation

- Component & screen-context checklist: [apple-hig-checklist.md](./references/apple-hig-checklist.md)
- Platform separation (`< 640px` iOS/iPadOS 27 vs `>= 640px` macOS 27): [platform-rules-ios-vs-macos.md](./references/platform-rules-ios-vs-macos.md)
- 25-component Apple & Figma mapping: [apple-reference-matrix.md](./references/apple-reference-matrix.md)
- Machine-readable evidence schemas: [evidence-schema.md](./references/evidence-schema.md)
- Dynamic multi-agent workflow: [design_audit_workflow.py](./scripts/design_audit_workflow.py)

## Step-by-Step Procedure

### 1. Inventory All 25 Components, Screen Contexts & Platforms
Inspect the public surface across:
- `crates/liquid-glass-ui/src/lib.rs` (17 structural/input/surface + 8 glass components = 25)
- `crates/liquid-glass-geometry/src/lib.rs` & `crates/liquid-glass-engine/src/lib.rs`
- `apps/gallery/src/` (`catalog-structural`, `catalog-glass`, `catalog-inputs`, `geometry`, `liquid-glass`)
- `examples/profile-editor/src/main.rs` (Geometry-only CJK reference app)

Audit each component inside its **actual screen context** and **platform viewport** (`< 640px` iOS/iPadOS 27 vs `>= 640px` macOS 27) using [apple-hig-checklist.md](./references/apple-hig-checklist.md) and [platform-rules-ios-vs-macos.md](./references/platform-rules-ios-vs-macos.md). Explicitly distinguish input roles: `TextInput` raw vs `GroupedInlineInput` vs `StandaloneInput` vs `SearchField` vs `SecureInput` vs `MultilineInput`.

### 2. Official Apple HIG & Figma MCP Reference Lookup
Invoke `apple-design-researcher` (or Phase 1 of [design_audit_workflow.py](./scripts/design_audit_workflow.py)) to cross-check:
1. Official Apple HIG (`developer.apple.com/design/human-interface-guidelines/`).
2. Apple Community Figma libraries via `call_mcp_tool` (`get_libraries`, `search_design_system` with `includeLibraryKeys` for `iOS and iPadOS 27` and `macOS 27`), recording `CATALOG_METADATA_ONLY_NO_COMMUNITY_FILEKEY` and `NO_DIRECT_APPLE_EQUIVALENT` honestly.
3. `gpui-glass` Figma (`64HIs2JdmDMdPCjaqYEqLh`) via `get_metadata`, `get_design_context` (`skillNames: "figma-design-to-code"`), and `get_screenshot`.

Maintain `.agents/audit/reference-matrix.json` and `.agents/audit/figma-conformance.json` matching [evidence-schema.md](./references/evidence-schema.md). Document any Apple HIG supersessions (e.g., Figma `1:173` Material underline drift) as `PASS_WITH_HIG_SUPERSESSION`.

### 3. Run Real Metal GPU, Detection-Probe & 5-Gate Verification
Execute the full verification harness from repository root:
```bash
./scripts/verify-design.sh --mode full
```
Verify **all 5 independent quality gates** in `.agents/audit/verification-report.json`:
1. `reference_conformance`: zero production anti-pattern violations, 25-component `reference-matrix.json`, `python3 scripts/test_harness_detection.py` (`PASS`), `cargo test -p liquid-glass-ui --test reference_conformance_probes` (`PASS`), and `apple-reference-challenger` (`PASS`). **`visual_regression == PASS` NEVER satisfies `reference_conformance`.**
2. `figma_conformance`: valid `figma-conformance.json` for `64HIs2JdmDMdPCjaqYEqLh` (`PASS` or `PASS_WITH_HIG_SUPERSESSION`).
3. `visual_regression`: 16 real Metal GPU captures (10 gallery desktop + 2 gallery `IOs + Touch + Compact` mobile views + 4 `examples/profile-editor` desktop `MacOS + Pointer` & mobile `IOs + Touch` Light/Dark views) within baseline diff thresholds.
4. `interaction_conformance`: state matrix, disabled suppression, Japanese IME, Geometry-only isolation.
5. `accessibility_conformance`: WCAG 2.1 AA contrast, `< 640px` `>= 44px` vs `>= 640px` `>= 28/36px` hit targets, and desktop focus rings.

### 4. Independent 6-Evaluator Critique
Run `run_workflow` with `ScriptPath: ".agents/skills/design-audit/scripts/design_audit_workflow.py"` (or Swarm) across **6** read-only evaluators:
1. `apple-reference-challenger` — adversarial check vs Apple HIG / `iOS and iPadOS 27` / `macOS 27` / `64HIs2JdmDMdPCjaqYEqLh` in screen contexts; hunts Web UI, Material Design, and legacy iOS contamination
2. `visual-design-critic` — inspects all 16 PNG captures via `read_file`
3. `geometry-reviewer` — audits continuous corners (`0.65`/`1.0`), concentricity, and clamping
4. `interaction-reviewer` — audits states, disabled suppression, `< 640px` adaptation, and Japanese IME
5. `gpu-rendering-verifier` — audits Metal captures, diffs, shaders, and `verification-report.json`
6. `accessibility-auditor` — audits WCAG 2.1 AA contrast, platform hit targets, and focus rings

Every evaluator MUST supply non-empty `evidence` citing Apple HIG URLs, `assetId`/node IDs, `file:line`, or capture PNG SHA-256s—never subjective opinions.

### 5. Remediate Findings Safely
Fix all `critical` and `major` findings while preserving:
- Public API compatibility (`gpui_glass::prelude::*`) and Japanese IME invariants
- Geometry-only feature isolation (`default-features = false, features = ["ui", "platform"]`)
- Detection capability (`python3 scripts/test_harness_detection.py` and `cargo test -p liquid-glass-ui --test reference_conformance_probes`)
- Anti-tamper invariants (zero probe fixtures inside `crates/*/src/` or `apps/*/src/`, zero weakened thresholds or disabled hooks).

### 6. Re-Capture, Independent Re-Review & Attestation
1. Re-run `./scripts/verify-design.sh --mode full`.
2. Update baselines only via `./scripts/verify-design.sh --update-baselines --reason "<reason>"` when pixel changes are intentional and approved.
3. Record `.agents/audit/independent-review.json` with all 6 evaluator verdicts, non-empty `evidence` per role, and SHA-256 bindings (`verification_report_sha256`, `reference_matrix_sha256`, `figma_conformance_sha256`).
4. Seal GPU attestation for CI via `./scripts/verify-design.sh --attest`.
