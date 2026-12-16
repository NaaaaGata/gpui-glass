---
name: design-audit
description: >-
  Audits, verifies, and fixes Apple HIG visual quality, continuous corner
  geometry, Liquid Glass optics, Japanese CJK typography/IME, and WCAG 2.1 AA
  accessibility across all 25 gpui-glass components using real Metal GPU
  captures and independent multi-agent critique. Use when reviewing UI
  components, running design verification, or fixing visual/accessibility
  regressions. Don't use for unrelated host app business logic such as
  meishi service.
---

# `design-audit` Runbook

Run an end-to-end, evidence-backed Apple HIG and rendering audit across `gpui-glass` without relying on implementer self-reports.

## References & Automation

- Component & HIG checklist: [apple-hig-checklist.md](./references/apple-hig-checklist.md)
- Machine-readable evidence schemas: [evidence-schema.md](./references/evidence-schema.md)
- Dynamic multi-agent workflow: [design_audit_workflow.py](./scripts/design_audit_workflow.py)

## Step-by-Step Procedure

### 1. Inventory All 25 Components & Scope
Inspect the public surface across:
- `crates/liquid-glass-ui/src/lib.rs` (17 structural/input/surface components + 8 glass components = 25)
- `crates/liquid-glass-geometry/src/lib.rs` (`GeometryShape`, `CornerRadii`, `CornerSmoothing`, `ConcentricContext`, `InsetEdges`, `GeometryBox`)
- `crates/liquid-glass-engine/src/lib.rs` (`GlassMaterial`, `GlassPreset`, `GlassPalette`, `GlassSurface`, `SpringState`)
- `crates/gpui-glass/src/lib.rs` (`init`, `application`, `prelude`, feature gating)
- `examples/profile-editor/src/main.rs` (Geometry-only CJK reference app)

Cross-check every component against [apple-hig-checklist.md](./references/apple-hig-checklist.md).

### 2. Official Apple HIG Clean-Room Research
Invoke `apple-design-researcher` (or Phase 1 of [design_audit_workflow.py](./scripts/design_audit_workflow.py)) to verify current official Apple Human Interface Guidelines for:
- Grouped inset lists, forms, navigation headers, and responsive breakpoints
- Concentric continuous corner curvature and Liquid Glass layering restraint
- Contrast, hit-target sizing, focus rings, and Japanese CJK typography/IME

Translate principles strictly into clean-room GPUI tokens—zero proprietary Apple assets.

### 3. Run Real Metal GPU & Static Verification
Execute the full verification harness from repository root:
```bash
./scripts/verify-design.sh --mode full
```
This must pass:
- `cargo check -p gpui-glass --no-default-features --features ui,platform` (Geometry-only build)
- `cargo test -p liquid-glass-ui --no-default-features`
- `cargo test --workspace` (including `design_system_audit` and `glass_design_audit`)
- `cargo check --manifest-path examples/profile-editor/Cargo.toml` + zero `liquid-glass-engine` leak check
- Real Metal GPU captures via `liquid-glass-gallery --features capture` across all 10 views (`catalog-structural`, `catalog-glass`, `catalog-inputs`, `geometry`, `liquid-glass --popover` × Light & Dark)
- Pixel diffs against `docs/screenshots/baselines/*.png` and `.agents/audit/verification-report.json` generation.

### 4. Independent Multi-Agent Critique
Run independent evaluation via **Dynamic Workflow** (`run_workflow` with `ScriptPath: ".agents/skills/design-audit/scripts/design_audit_workflow.py"`) or **Swarm** using the 5 read-only evaluator agents:
1. `visual-design-critic` — inspects actual PNG captures via `read_file`
2. `geometry-reviewer` — audits continuous corners, concentricity, and clamping
3. `interaction-reviewer` — audits states, disabled suppression, and Japanese IME
4. `gpu-rendering-verifier` — audits Metal captures, diffs, shaders, and `verification-report.json`
5. `accessibility-auditor` — audits WCAG 2.1 AA contrast, hit targets, and focus rings

Evaluators MUST adhere to [evidence-schema.md](./references/evidence-schema.md) and never trust implementer claims without source, test, or PNG evidence.

### 5. Remediate Findings Safely
Fix all `critical` and `major` findings while preserving:
- Public API compatibility (`gpui_glass::prelude::*`)
- Japanese IME UTF-8/grapheme/marked-text invariants
- Geometry-only feature isolation (`default-features = false, features = ["ui", "platform"]`)
- Anti-gaming rules (never weaken WCAG thresholds or disable hooks/tests)

### 6. Re-Capture, Independent Re-Review & Attestation
1. Re-run `./scripts/verify-design.sh --mode full`.
2. If an intentional visual improvement changed pixels, update baselines explicitly via `./scripts/verify-design.sh --update-baselines --reason "<reason>"` and include before/after comparison.
3. Have independent verifiers re-inspect the new report and PNGs and write `.agents/audit/independent-review.json` matching [evidence-schema.md](./references/evidence-schema.md).
4. Seal GPU verification for CI with:
   ```bash
   ./scripts/verify-design.sh --attest
   ```
   Confirm `.agents/audit/gpu-attestation.json` matches the final `source_tree_fingerprint`.
