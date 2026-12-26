from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from typing import Any
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "generate_public_api_reference.py"
SPEC = importlib.util.spec_from_file_location("public_api_reference", SCRIPT)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError(f"cannot load generator at {SCRIPT}")
GENERATOR = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GENERATOR)


def function_item(
    name: str, inputs: list[list[Any]], output: dict[str, Any] | None, docs: str = ""
) -> dict[str, Any]:
    return {
        "name": name,
        "visibility": "public",
        "docs": docs,
        "attrs": [],
        "span": {"filename": "src/lib.rs", "begin": [1, 1], "end": [1, 2]},
        "inner": {
            "function": {
                "sig": {"inputs": inputs, "output": output, "is_c_variadic": False},
                "generics": {"params": [], "where_predicates": []},
                "header": {
                    "is_const": False,
                    "is_async": False,
                    "is_unsafe": False,
                    "abi": "Rust",
                },
                "has_body": True,
            }
        },
    }


class TypeRenderingTests(unittest.TestCase):
    def test_renders_representative_types(self) -> None:
        cases = [
            ({"primitive": "usize"}, "usize"),
            (
                {
                    "borrowed_ref": {
                        "lifetime": "'a",
                        "is_mutable": False,
                        "type": {"primitive": "str"},
                    }
                },
                "&'a str",
            ),
            (
                {"tuple": [{"primitive": "u8"}, {"generic": "T"}]},
                "(u8, T)",
            ),
            (
                {
                    "resolved_path": {
                        "path": "Result",
                        "id": 1,
                        "args": {
                            "angle_bracketed": {
                                "args": [
                                    {"type": {"generic": "T"}},
                                    {"type": {"resolved_path": {"path": "Error", "id": 2, "args": None}}},
                                ],
                                "constraints": [],
                            }
                        },
                    }
                },
                "Result<T, Error>",
            ),
        ]
        for value, expected in cases:
            with self.subTest(expected=expected):
                self.assertEqual(GENERATOR.render_type(value), expected)

    def test_unknown_load_bearing_type_fails_closed(self) -> None:
        with self.assertRaisesRegex(GENERATOR.RustdocShapeError, "mystery"):
            GENERATOR.render_type({"mystery": {"raw": "must not leak"}})


class CallableTests(unittest.TestCase):
    def test_extracts_parameters_and_return_type(self) -> None:
        item = function_item(
            "parse",
            [
                ["input", {"borrowed_ref": {"lifetime": None, "is_mutable": False, "type": {"primitive": "str"}}}],
                ["limit", {"primitive": "usize"}],
            ],
            {"resolved_path": {"path": "Result", "id": 1, "args": None}},
        )
        self.assertEqual(
            GENERATOR.callable_parts(item),
            ([('input', '&str'), ('limit', 'usize')], 'Result'),
        )

    def test_classifies_constructor_and_chainable_builder_by_shape(self) -> None:
        constructor = function_item("create", [], {"generic": "Self"})
        chainable = function_item(
            "with_name",
            [["self", {"generic": "Self"}], ["name", {"primitive": "str"}]],
            {"generic": "Self"},
        )
        self.assertEqual(GENERATOR.classify_callable("create", constructor, "Builder"), "constructor")
        self.assertEqual(
            GENERATOR.classify_callable("with_name", chainable, "Builder"),
            "chainable builder method",
        )


class SyntheticRustdocTests(unittest.TestCase):
    def test_renders_struct_field_enum_variant_and_method(self) -> None:
        data = {
            "root": 1,
            "paths": {
                "1": {"crate_id": 0, "path": ["scimera"], "kind": "module"},
                "2": {"crate_id": 0, "path": ["scimera", "v2"], "kind": "module"},
                "3": {"crate_id": 0, "path": ["scimera", "v2", "Widget"], "kind": "struct"},
                "6": {"crate_id": 0, "path": ["scimera", "v2", "Mode"], "kind": "enum"},
                "9": {
                    "crate_id": 0,
                    "path": ["scimera", "v2", "Widget", "new"],
                    "kind": "function",
                },
            },
            "index": {
                "1": {
                    "name": "scimera", "visibility": "public", "docs": "Crate.", "attrs": [], "span": None,
                    "inner": {"module": {"is_crate": True, "items": [2], "is_stripped": False}},
                },
                "2": {
                    "name": "v2", "visibility": "public", "docs": "Facade.", "attrs": [], "span": None,
                    "inner": {"module": {"is_crate": False, "items": [3, 6], "is_stripped": False}},
                },
                "3": {
                    "name": "Widget", "visibility": "public", "docs": "A widget.", "attrs": [],
                    "span": {"filename": "src/lib.rs", "begin": [3, 1], "end": [6, 2]},
                    "inner": {"struct": {"kind": {"plain": {"fields": [4], "has_stripped_fields": False}}, "generics": {"params": [], "where_predicates": []}, "impls": [8]}},
                },
                "4": {
                    "name": "name", "visibility": "public", "docs": "Widget name.", "attrs": [], "span": None,
                    "inner": {"struct_field": {"resolved_path": {"path": "String", "id": 20, "args": None}}},
                },
                "6": {
                    "name": "Mode", "visibility": "public", "docs": "Mode.", "attrs": [], "span": None,
                    "inner": {"enum": {"variants": [7], "generics": {"params": [], "where_predicates": []}, "impls": []}},
                },
                "7": {
                    "name": "Fast", "visibility": "public", "docs": "Fast mode.", "attrs": [], "span": None,
                    "inner": {"variant": {"kind": "plain", "discriminant": None}},
                },
                "8": {
                    "name": None, "visibility": "default", "docs": None, "attrs": [], "span": None,
                    "inner": {"impl": {"is_unsafe": False, "generics": {"params": [], "where_predicates": []}, "provided_trait_methods": [], "trait": None, "for": {"resolved_path": {"path": "Widget", "id": 3, "args": None}}, "items": [9], "is_negative": False, "is_synthetic": False, "blanket_impl": None}},
                },
                "9": function_item("new", [], {"generic": "Self"}, "Creates a widget."),
            },
        }
        with tempfile.TemporaryDirectory() as temporary:
            source = Path(temporary) / "rustdoc.json"
            source.write_text(json.dumps(data), encoding="utf-8")
            output = Path(temporary) / "api"
            output.mkdir()
            notes = output / "notes.md"
            notes.write_text("human notes", encoding="utf-8")
            stale = output / "stale.md"
            stale.write_text(GENERATOR.GENERATED_MARKER, encoding="utf-8")

            subprocess.run(
                [sys.executable, SCRIPT, "--input", source, "--output", output],
                check=True,
                stdout=subprocess.PIPE,
            )

            overview = output / "overview.md"
            self.assertEqual(set(output.iterdir()), {overview, notes, stale})
            self.assertEqual(notes.read_text(encoding="utf-8"), "human notes")
            self.assertEqual(stale.read_text(encoding="utf-8"), GENERATOR.GENERATED_MARKER)
            rendered = overview.read_text(encoding="utf-8")

        self.assertIn("`v2::Widget`", rendered)
        self.assertIn("/// Widget name.\n    name: String,", rendered)
        self.assertIn("/// Fast mode.\n    Fast,", rendered)
        self.assertIn("impl Widget {\n    /// Creates a widget.\n    fn new() -> Self;", rendered)
        self.assertEqual(rendered.count("fn new("), 1)

    def test_overview_shows_the_signatures_a_caller_writes(self) -> None:
        def type_path(name: str, *args: dict[str, Any]) -> dict[str, Any]:
            arguments = {"angle_bracketed": {"args": list(args), "constraints": []}}
            return {"resolved_path": {"path": name, "id": 90, "args": arguments if args else None}}

        def item(name: str | None, inner: dict[str, Any], docs: str | None = None) -> dict[str, Any]:
            return {
                "name": name, "visibility": "public", "docs": docs, "attrs": [],
                "span": None, "inner": inner,
            }

        def implementation(trait: dict[str, Any] | None, *items: int) -> dict[str, Any]:
            return item(None, {"impl": {"trait": trait, "items": list(items)}})

        generics = {"params": [], "where_predicates": []}
        into_string = {
            "trait_bound": {
                "trait": {"path": "Into", "args": None}, "generic_params": [], "modifier": "none",
            }
        }
        rename = function_item(
            "rename",
            [
                ["self", {"borrowed_ref": {"lifetime": None, "is_mutable": True, "type": {"generic": "Self"}}}],
                ["name", {"impl_trait": [into_string]}],
            ],
            None,
            "Renames it, like [`Self::new`].\n\nLong explanation.",
        )
        rename["attrs"] = [{"other": 'CfgTrace([NameValue { name: "feature", value: Some("http") }])'}]
        rename["inner"]["function"]["generics"] = {
            "params": [
                {
                    "name": "impl Into",
                    "kind": {"type": {"bounds": [into_string], "default": None, "is_synthetic": True}},
                }
            ],
            "where_predicates": [],
        }
        struct = {
            "struct": {
                "kind": {"plain": {"fields": [], "has_stripped_fields": True}},
                "generics": generics,
                "impls": [4, 5, 6],
            }
        }
        data = {
            "root": 1,
            "paths": {
                "3": {"crate_id": 0, "path": ["scimera", "v2", "widget", "Widget"], "kind": "struct"},
            },
            "index": {
                "1": item("scimera", {"module": {"items": [2]}}),
                "2": item("v2", {"module": {"items": [3]}}),
                "3": item("Widget", struct, "A widget."),
                "4": implementation(None, 7, 8, 9),
                "5": implementation({"path": "Clone", "args": None}),
                "6": implementation(
                    {"path": "From", "args": {"angle_bracketed": {"args": [{"type": type_path("crate::v2::ScimError")}], "constraints": []}}}
                ),
                "7": rename,
                "8": function_item("new", [], {"generic": "Self"}, "Creates it."),
                "9": item("MAX", {"assoc_const": {"type": {"primitive": "usize"}, "value": "1"}}),
            },
        }

        overview = GENERATOR.render_overview(data)

        self.assertIn(
            "\n".join(
                [
                    "struct Widget {",
                    "    // private fields",
                    "}",
                    "",
                    "impl Widget {",
                    "    const MAX: usize;",
                    "    /// Creates it.",
                    "    fn new() -> Self;",
                    "    /// Renames it, like `Self::new`.",
                    "    fn rename(&mut self, name: impl Into); // feature: http",
                    "}",
                ]
            ),
            overview,
        )
        self.assertIn("Implements `From<ScimError>`.", overview)
        self.assertIn("[`Widget`](#scimera-v2-widget)", overview)
        self.assertIn('<a id="scimera-v2-widget"></a>', overview)

    def test_lists_an_item_at_its_reachable_path_with_its_feature(self) -> None:
        def item(
            name: str | None, inner: dict[str, Any], visibility: str = "public",
            attrs: tuple[dict[str, str], ...] = (),
        ) -> dict[str, Any]:
            return {
                "name": name, "visibility": visibility, "docs": None, "attrs": list(attrs),
                "span": None, "inner": inner,
            }

        def module(*items: int) -> dict[str, Any]:
            return {"module": {"is_crate": False, "items": list(items), "is_stripped": False}}

        gate = {"other": 'CfgTrace([NameValue { name: "feature", value: Some("http") }])'}
        struct = {
            "struct": {
                "kind": "unit",
                "generics": {"params": [], "where_predicates": []},
                "impls": [],
            }
        }
        use = {"use": {"source": "hidden::Widget", "name": "Widget", "id": 4, "is_glob": False}}
        data = {
            "root": 1,
            "paths": {
                "1": {"crate_id": 0, "path": ["scimera"], "kind": "module"},
                "2": {"crate_id": 0, "path": ["scimera", "v2"], "kind": "module"},
                "4": {
                    "crate_id": 0,
                    "path": ["scimera", "v2", "hidden", "Widget"],
                    "kind": "struct",
                },
                "5": {
                    "crate_id": 0,
                    "path": ["scimera", "v2", "hidden", "Sealed"],
                    "kind": "struct",
                },
            },
            "index": {
                "1": item("scimera", module(2)),
                "2": item("v2", module(3, 6)),
                "3": item("hidden", module(4, 5), visibility="crate"),
                "4": item("Widget", struct),
                "5": item("Sealed", struct),
                "6": item(None, use, attrs=(gate,)),
            },
        }

        overview = GENERATOR.render_overview(data)
        self.assertIn("`v2::Widget`", overview)
        self.assertIn("Needs the feature `http`.", overview)
        self.assertNotIn("v2::hidden", overview)
        self.assertNotIn("Sealed", overview)


if __name__ == "__main__":
    unittest.main()
