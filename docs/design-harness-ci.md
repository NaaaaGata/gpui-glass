# Design Harness CI & Branch Protection Guide

This repository enforces an automated **Apple HIG + Metal GPU Visual Design Quality Gate** across local development, Antigravity agent workflows, and GitHub Actions CI.

## Workflow Architecture

1. **`.github/workflows/ci.yml`** (`macOS CI & Design Quality Gate`):
   - **`macos-build-and-static-design-gate`** (`runs-on: macos-15`):
     - Checks the Geometry-only facade (`cargo check -p gpui-glass --no-default-features --features ui,platform`).
     - Runs Geometry-only UI & Japanese IME tests (`cargo test -p liquid-glass-ui --no-default-features`).
     - Runs the full workspace test suite (`cargo test --workspace`), including WCAG contrast, concentric geometry, and Liquid Glass material audit tests.
     - Verifies `examples/profile-editor` compiles cleanly and has **zero** `liquid-glass-engine` transitive dependency.
     - Runs `cargo test -p liquid-glass-ui --test reference_conformance_probes` (positive & negative detection of concentricity, WCAG contrast, iOS `< 44px` vs macOS `< 28px` hit targets, and adaptive focus rules).
     - Runs `python3 scripts/test_harness_detection.py` (isolated `tempfile` detection tests across all 7 Apple HIG anti-patterns, ensuring zero probe files exist in production `src/`).
     - Executes `python3 .agents/hooks/test_hooks.py` to verify Antigravity anti-tamper and stop-gate hooks.
     - Runs `./scripts/verify-design.sh --mode static` to validate static invariants, CJK font usage, corner smoothing consistency, reference matrix / Figma conformance, and harness integrity.

### 5 Separated Quality Gates

`.agents/audit/verification-report.json` evaluates five strictly independent gates (passing `visual_regression` NEVER implies passing `reference_conformance`):

1. **`reference_conformance`**: Production anti-pattern scan (`0` violations across all 7 anti-patterns), `scripts/test_harness_detection.py`, `reference_conformance_probes`, `.agents/audit/reference-matrix.json` (all 25 components vs `iOS and iPadOS 27` / `macOS 27`), and `apple-reference-challenger` verdict in `independent-review.json`.
2. **`figma_conformance`**: `.agents/audit/figma-conformance.json` bound to `file_key = 64HIs2JdmDMdPCjaqYEqLh` with non-empty inspected node IDs (`PASS` or `PASS_WITH_HIG_SUPERSESSION`).
3. **`visual_regression`**: 12 Metal GPU captures (10 desktop `2720x1586` + 2 `< 640px` mobile `430x860` views) diffed pixel-by-pixel against `docs/screenshots/baselines/*.png` (or `gpu-attestation.json` in hosted CI).
4. **`interaction_conformance`**: Japanese IME (`TextInputState`), disabled cursor/callback suppression, keyboard focus, CJK font, and corner smoothing invariants.
5. **`accessibility_conformance`**: WCAG 2.1 AA contrast (`>= 4.5:1` text, `>= 3.0:1` UI/focus) and platform-separated hit targets (`>= 44px` iOS `< 640px`, `>= 28px` macOS `>= 640px`).
   - **`macos-gpu-visual-verification`** (`runs-on: macos-15`):
     - Runs `./scripts/verify-design.sh --mode ci-gpu-check`.
     - **Never treats a missing GPU on GitHub-hosted runners as GPU-verified.** On hosted `macos-15` VMs without a Metal display/GPU render device, the check passes **only** if a valid committed `.agents/audit/gpu-attestation.json` matches the current `source_tree_fingerprint`, baselines, and independent review. Otherwise it fails loudly and prints remediation steps to `$GITHUB_STEP_SUMMARY`.
   - **`design-quality-gate`** (`needs: [macos-build-and-static-design-gate, macos-gpu-visual-verification]`):
     - Single aggregate status check required by `main` branch protection. Fails if either upstream job fails or is cancelled.

2. **`.github/workflows/design-gpu-runner.yml`** (`Design GPU Runner (Apple Silicon Metal)`):
   - Runs on self-hosted Apple Silicon Metal GPU runners (`runs-on: [self-hosted, macOS, ARM64, metal-gpu]`).
   - Triggers via `workflow_dispatch` or on `pull_request` events when the PR carries the **`gpu-verify`** label.
   - Executes `./scripts/verify-design.sh --mode full` (capturing all 10 light/dark Metal GPU views via `cargo run -p liquid-glass-gallery --features capture`, diffing against `docs/screenshots/baselines/*.png`, and generating `.agents/audit/verification-report.json`) and uploads `.agents/audit/` as a workflow artifact.

---

## Enforcing `design-quality-gate` on `main`

To prevent merging PRs into `main` when `design-quality-gate` fails, configure **either** a GitHub Repository Ruleset (recommended) **or** Legacy Branch Protection.

### Option A: GitHub Web UI (Repository Rulesets — Recommended)

1. Open your repository on GitHub and navigate to **Settings → Rules → Rulesets → New ruleset → New branch ruleset**.
2. Set **Ruleset Name** to `Protect main (Design Quality Gate)` and **Enforcement status** to **Active**.
3. Under **Target branches**, click **Add target → Include default branch** (or pattern `main`).
4. Enable:
   - **Restrict deletions**
   - **Block force pushes**
   - **Require a pull request before merging** (recommended: require 1 approval + dismiss stale reviews on new commits).
   - **Require status checks to pass** → **Require branches to be up to date before merging** → click **Add checks** and add:
     - `design-quality-gate`
5. Click **Create**.

### Option B: GitHub CLI (`gh api`) — Repository Ruleset

Replace `{owner}` and `{repo}` with your GitHub organization/username and repository name:

```bash
gh api \
  --method POST \
  -H "Accept: application/vnd.github+json" \
  /repos/{owner}/{repo}/rulesets \
  --input - <<'EOF'
{
  "name": "Protect main (Design Quality Gate)",
  "target": "branch",
  "enforcement": "active",
  "conditions": {
    "ref_name": {
      "include": ["~DEFAULT_BRANCH"],
      "exclude": []
    }
  },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    {
      "type": "pull_request",
      "parameters": {
        "required_approving_review_count": 1,
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": false,
        "require_last_push_approval": false,
        "required_review_thread_resolution": true
      }
    },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": true,
        "do_not_enforce_on_create": false,
        "required_status_checks": [
          { "context": "design-quality-gate" }
        ]
      }
    }
  ]
}
EOF
```

### Option C: GitHub CLI (`gh api`) — Legacy Branch Protection

```bash
gh api \
  --method PUT \
  -H "Accept: application/vnd.github+json" \
  /repos/{owner}/{repo}/branches/main/protection \
  --input - <<'EOF'
{
  "required_status_checks": {
    "strict": true,
    "contexts": ["design-quality-gate"]
  },
  "enforce_admins": true,
  "required_pull_request_reviews": {
    "dismiss_stale_reviews": true,
    "required_approving_review_count": 1
  },
  "restrictions": null,
  "allow_force_pushes": false,
  "allow_deletions": false
}
EOF
```

---

## Attaching a Self-Hosted Apple Silicon Metal GPU Runner

Because GPUI's `liquid-glass-engine` renders live Metal refraction, blur, and SDF morphing shaders onto an actual macOS compositor surface, visual verification requires an Apple Silicon Mac with an active display/GPU session.

1. **Provision the Mac** (Apple Silicon M1/M2/M3/M4, macOS 15+):
   - Install Xcode Command Line Tools (`xcode-select --install`).
   - Install Rust stable (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).
   - Ensure Python 3 (`python3 --version`) is installed (stdlib only, no third-party pip packages required).
   - Keep an active GUI login session (or virtual display driver) unlocked so Metal `CAMetalLayer` / GPUI `render_to_image()` succeeds without headless display errors.

2. **Register the GitHub Actions Runner**:
   - In GitHub: **Settings → Actions → Runners → New self-hosted runner** (macOS / ARM64).
   - Follow the download & `./config.sh` steps, adding the custom label **`metal-gpu`** alongside the defaults (`self-hosted`, `macOS`, `ARM64`):
     ```bash
     ./config.sh \
       --url https://github.com/{owner}/{repo} \
       --token <REGISTRATION_TOKEN> \
       --name apple-silicon-metal-01 \
       --labels self-hosted,macOS,ARM64,metal-gpu
     ```
   - Run the runner interactively inside the logged-in GUI session (`./run.sh`) or as a user LaunchAgent (`./svc.sh install && ./svc.sh start`) so it inherits the Aqua/WindowServer GUI context required by Metal.

3. **Generate & Commit GPU Attestation Locally (for hosted CI PRs)**:
   If you are developing on a local Apple Silicon Mac without a persistent self-hosted runner:
   ```bash
   ./scripts/verify-design.sh --mode full
   # Run independent multi-agent review to produce .agents/audit/independent-review.json
   ./scripts/verify-design.sh --attest
   ```
   Commit `.agents/audit/verification-report.json`, `.agents/audit/independent-review.json`, and `.agents/audit/gpu-attestation.json` with your PR so `macos-gpu-visual-verification` can cryptographically verify the source tree fingerprint, baseline SHA-256s, and review verdict.
