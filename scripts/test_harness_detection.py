#!/usr/bin/env python3
"""
Detection capability test suite for gpui-glass reference conformance rules.
Uses tempfile.TemporaryDirectory() exclusively so zero bad-design probes exist
inside crates/*/src/ or apps/*/src/ or examples/*/src/.
"""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPTS_DIR.parent
sys.path.insert(0, str(SCRIPTS_DIR))

import verify_design as vd  # noqa: E402


class TestDetectionCapabilities(unittest.TestCase):
    def test_negative_probes_source_and_spec(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)

            # 1. grouped_form_grey_box_input (boxed inputs + Material .border_b underline)
            p1 = tmp / "bad_form.rs"
            p1.write_text(
                'FormSection::new("f", p).row(TextInput::filled("ti", st, p));\n',
                encoding="utf-8",
            )
            v1 = vd.analyze_design_conformance(p1.read_text(), "apps/gallery/src/bad_form.rs")
            self.assertIn("grouped_form_grey_box_input", {v["rule_id"] for v in v1})
            p1_mat = tmp / "bad_underline.rs"
            p1_mat.write_text(
                "match self.variant { TextInputVariant::Borderless => { container = container.border_b(px(1.5)); } }\n",
                encoding="utf-8",
            )
            v1_mat = vd.analyze_design_conformance(
                p1_mat.read_text(), "crates/liquid-glass-ui/src/components/text_input.rs"
            )
            self.assertIn("grouped_form_grey_box_input", {v["rule_id"] for v in v1_mat})
            sv1 = vd.audit_spec_dict(
                {"container": "FormSection", "children": [{"input_variant": "Filled"}]}
            )
            self.assertIn("grouped_form_grey_box_input", {v["rule_id"] for v in sv1})
            sv1_mat = vd.audit_spec_dict({"input_variant": "Borderless", "border_b": True})
            self.assertIn("grouped_form_grey_box_input", {v["rule_id"] for v in sv1_mat})

            # 2. broken_corners_or_concentricity (panels, concentricity, circular focus_ring_overlay & glass .rounded)
            p2 = tmp / "bad_corners.rs"
            p2.write_text(
                'ContinuousCard::new("c", p).rounded(px(12.0));\n'
                'ConcentricContainer::new("o", 20.0, 12.0).continuous_rounded(14.0, 0.65);\n',
                encoding="utf-8",
            )
            v2 = vd.analyze_design_conformance(p2.read_text(), "apps/gallery/src/bad_corners.rs")
            self.assertIn("broken_corners_or_concentricity", {v["rule_id"] for v in v2})
            p2_focus = tmp / "bad_focus.rs"
            p2_focus.write_text(
                "pub(crate) fn focus_ring_overlay(r: f32, c: Hsla) -> Div { div().rounded(px(r + 3.0)) }\n",
                encoding="utf-8",
            )
            v2_focus = vd.analyze_design_conformance(p2_focus.read_text(), "crates/liquid-glass-ui/src/theme.rs")
            self.assertIn("broken_corners_or_concentricity", {v["rule_id"] for v in v2_focus})
            p2_glass = tmp / "icon_button.rs"
            p2_glass.write_text("let ring = div().rounded(px(12.0));\n", encoding="utf-8")
            v2_glass = vd.analyze_design_conformance(
                p2_glass.read_text(), "crates/liquid-glass-ui/src/components/icon_button.rs"
            )
            self.assertIn("broken_corners_or_concentricity", {v["rule_id"] for v in v2_glass})
            sv2 = vd.audit_spec_dict(
                {"kind": "card", "outer_radius": 20.0, "padding": 12.0, "inner_radius": 14.0, "smoothing": 0.0}
            )
            self.assertIn("broken_corners_or_concentricity", {v["rule_id"] for v in sv2})
            sv2_focus = vd.audit_spec_dict({"focus_ring_circular": True})
            self.assertIn("broken_corners_or_concentricity", {v["rule_id"] for v in sv2_focus})

            # 3. excessive_borders_and_shadows
            p3 = tmp / "bad_shadow.rs"
            p3.write_text(
                'InsetGroupedList::new("g", p).border(px(2.5)).shadow(vec![]);\n',
                encoding="utf-8",
            )
            v3 = vd.analyze_design_conformance(p3.read_text(), "apps/gallery/src/bad_shadow.rs")
            self.assertIn("excessive_borders_and_shadows", {v["rule_id"] for v in v3})
            sv3 = vd.audit_spec_dict(
                {"container": "InsetGroupedList", "border_width": 2.5, "has_shadow": True}
            )
            self.assertIn("excessive_borders_and_shadows", {v["rule_id"] for v in sv3})
            sv3_nested = vd.audit_spec_dict({"nested_glass": True, "without_outer_shadow": False})
            self.assertIn("excessive_borders_and_shadows", {v["rule_id"] for v in sv3_nested})

            # 4. inappropriate_liquid_glass
            p4 = tmp / "bad_glass.rs"
            p4.write_text(
                'FormSection::new("f", p).row(glass_surface("x", mat, mode));\n',
                encoding="utf-8",
            )
            v4 = vd.analyze_design_conformance(p4.read_text(), "examples/profile-editor/src/main.rs")
            self.assertIn("inappropriate_liquid_glass", {v["rule_id"] for v in v4})
            sv4 = vd.audit_spec_dict({"container": "FormSection", "uses_glass": True})
            self.assertIn("inappropriate_liquid_glass", {v["rule_id"] for v in sv4})

            # 5. insufficient_touch_target (desktop <28px + profile-editor mobile <44px)
            p5 = tmp / "bad_target.rs"
            p5.write_text(
                'CapsuleButton::new("b", "Go", p).height(20.0);\n',
                encoding="utf-8",
            )
            v5 = vd.analyze_design_conformance(p5.read_text(), "apps/gallery/src/bad_target.rs")
            self.assertIn("insufficient_touch_target", {v["rule_id"] for v in v5})
            p5_mob = tmp / "profile_bad_mobile.rs"
            p5_mob.write_text(
                'if is_mobile { let b = CapsuleButton::new("save", "保存", p).size(SurfaceButtonSize::Small); let r = SettingsRow::new("r", "Row", p).min_height(38.0); }\n',
                encoding="utf-8",
            )
            v5_mob = vd.analyze_design_conformance(
                p5_mob.read_text(), "examples/profile-editor/src/main.rs"
            )
            self.assertIn("insufficient_touch_target", {v["rule_id"] for v in v5_mob})
            sv5_ios = vd.audit_spec_dict({"interactive": True, "viewport_width": 430, "height": 36.0})
            sv5_mac = vd.audit_spec_dict({"interactive": True, "viewport_width": 1280, "height": 24.0})
            self.assertIn("insufficient_touch_target", {v["rule_id"] for v in sv5_ios})
            self.assertIn("insufficient_touch_target", {v["rule_id"] for v in sv5_mac})

            # 6. low_contrast_palette
            p6 = tmp / "theme.rs"
            p6.write_text("let accent = Hsla::from(rgba(0x0A7AFFFF));\n", encoding="utf-8")
            v6 = vd.analyze_design_conformance(p6.read_text(), "crates/liquid-glass-ui/src/theme.rs")
            self.assertIn("low_contrast_palette", {v["rule_id"] for v in v6})
            sv6 = vd.audit_spec_dict({"fg_hex": "#9A9AA2", "bg_hex": "#FFFFFF", "contrast_kind": "normal_text"})
            self.assertIn("low_contrast_palette", {v["rule_id"] for v in sv6})

            # 7. unnecessary_container_nesting
            p7 = tmp / "bad_nest.rs"
            p7.write_text(
                'ContinuousCard::new("outer", p).child(ContinuousCard::new("inner", p));\n',
                encoding="utf-8",
            )
            v7 = vd.analyze_design_conformance(p7.read_text(), "apps/gallery/src/bad_nest.rs")
            self.assertIn("unnecessary_container_nesting", {v["rule_id"] for v in v7})
            sv7 = vd.audit_spec_dict(
                {"container": "ContinuousCard", "children": [{"container": "InsetGroupedList", "children": []}]}
            )
            self.assertIn("unnecessary_container_nesting", {v["rule_id"] for v in sv7})

    def test_positive_apple_native_controls_pass(self):
        good_src = """
        let form = FormSection::new("profile", p)
            .radius(20.0)
            .inline_input("name", "氏名", state, "入力");
        let card = ContinuousCard::new("card", p)
            .radius(24.0)
            .padding(InsetEdges::all(12.0));
        let inner = ConcentricContainer::new("inner", 24.0, 12.0)
            .continuous_rounded(12.0, 0.65);
        let btn = CapsuleButton::new("ok", "保存", p).height(38.0);
        """
        self.assertEqual(vd.analyze_design_conformance(good_src, "apps/gallery/src/good.rs"), [])
        self.assertEqual(
            vd.audit_spec_dict(
                {
                    "container": "FormSection",
                    "kind": "section",
                    "smoothing": 0.65,
                    "outer_radius": 24.0,
                    "padding": 12.0,
                    "inner_radius": 12.0,
                    "border_width": 0.0,
                    "has_shadow": False,
                    "uses_glass": False,
                    "interactive": True,
                    "viewport_width": 430,
                    "height": 44.0,
                    "fg_hex": "#161618",
                    "bg_hex": "#FFFFFF",
                    "children": [{"input_variant": "Borderless"}],
                }
            ),
            [],
        )

    def test_production_tree_clean_and_no_probe_files_in_src(self):
        for src_dir in (
            REPO_ROOT / "crates",
            REPO_ROOT / "apps",
            REPO_ROOT / "examples",
        ):
            for rs_file in src_dir.rglob("*.rs"):
                if "src/" not in rs_file.relative_to(REPO_ROOT).as_posix():
                    continue
                self.assertNotIn("probe", rs_file.name.lower())
        scan = vd.run_production_anti_pattern_scan(REPO_ROOT)
        self.assertEqual(scan["status"], "PASS", f"Production scan violations: {scan['violations']}")

    def test_16_views_and_decoupled_modality_and_figma_pass(self):
        self.assertEqual(len(vd.CAPTURE_VIEWS), 16)
        self.assertEqual(len(vd.REQUIRED_VIEWS), 16)
        view_map = dict(vd.CAPTURE_VIEWS)
        for v in (
            "profile-editor-light",
            "profile-editor-dark",
            "profile-editor-mobile-light",
            "profile-editor-mobile-dark",
        ):
            self.assertIn(v, view_map)
        self.assertEqual(
            view_map["profile-editor-light"],
            ["--platform", "macos", "--modality", "pointer", "--width", "1024", "--height", "820"],
        )
        self.assertEqual(
            view_map["profile-editor-mobile-dark"],
            ["--platform", "ios", "--modality", "touch", "--width", "430", "--height", "860", "--dark"],
        )

        # Decoupled UiEnvironment spec checks: wide 1024px Touch requires >=44px; narrow 430px MacOS Pointer allows >=28px
        wide_touch_fail = vd.audit_spec_dict(
            {"interactive": True, "viewport_width": 1024, "platform": "IpadOS", "modality": "Touch", "height": 36.0}
        )
        self.assertIn("insufficient_touch_target", {v["rule_id"] for v in wide_touch_fail})
        narrow_mac_ok = vd.audit_spec_dict(
            {"interactive": True, "viewport_width": 430, "platform": "MacOS", "modality": "Pointer", "height": 34.0}
        )
        self.assertEqual(narrow_mac_ok, [])

        with tempfile.TemporaryDirectory() as td:
            fc_path = Path(td) / "figma-conformance.json"
            orig_path = vd.FIGMA_CONFORMANCE_PATH
            try:
                vd.FIGMA_CONFORMANCE_PATH = fc_path
                fc_path.write_text(
                    json.dumps(
                        {
                            "file_key": vd.REQUIRED_FIGMA_FILE_KEY,
                            "inspected_nodes": ["1:56", "4:3"],
                            "status": "PASS",
                            "superseded_drifts": [],
                        }
                    ),
                    encoding="utf-8",
                )
                res_pass = vd.validate_figma_conformance()
                self.assertEqual(res_pass["status"], "PASS")
                self.assertEqual(res_pass["gate_status"], "PASS")

                fc_path.write_text(
                    json.dumps(
                        {
                            "file_key": vd.REQUIRED_FIGMA_FILE_KEY,
                            "inspected_nodes": ["1:56", "4:3"],
                            "status": "PASS",
                            "superseded_drifts": [{"node_id": "1:173"}],
                        }
                    ),
                    encoding="utf-8",
                )
                res_fail = vd.validate_figma_conformance()
                self.assertEqual(res_fail["status"], "FAIL")
            finally:
                vd.FIGMA_CONFORMANCE_PATH = orig_path


if __name__ == "__main__":
    runner = unittest.TextTestRunner(verbosity=2)
    res = runner.run(unittest.defaultTestLoader.loadTestsFromModule(sys.modules[__name__]))
    print(f"DETECTION_SUMMARY: run={res.testsRun} failures={len(res.failures)} errors={len(res.errors)}")
    sys.exit(0 if res.wasSuccessful() else 1)
