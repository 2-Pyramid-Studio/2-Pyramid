#!/usr/bin/env python3
"""无需第三方依赖的版本/BUILD 规范测试：python tools/test_versioning.py。"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import versioning as v  # noqa: E402


class VersioningTests(unittest.TestCase):
    def test_schema_examples(self) -> None:
        cases = [
            ("2.210.0-beta.1", "direct", "actions", "22100.01.01.1", 2210001011),
            ("2.210.0-beta.2", "direct", "actions", "22100.02.01.1", 2210002011),
            ("2.210.0-beta.10", "direct", "actions", "22100.10.01.1", 2210010011),
            ("2.210.0", "direct", "actions", "22100.99.01.1", 2210099011),
            ("2.210.0", "store", "local", "22100.99.02.2", 2210099022),
            ("2.210.0", "direct", "local", "22100.99.01.2", 2210099012),
            ("2.210.1-beta.1", "direct", "actions", "22101.01.01.1", 2210101011),
            ("2.210.1", "direct", "actions", "22101.99.01.1", 2210199011),
            ("2.211.0-beta.1", "direct", "actions", "22110.01.01.1", 2211001011),
        ]
        for version, variant, origin, grouped, number in cases:
            with self.subTest(version=version, variant=variant, origin=origin):
                info = v.derive_build(version, variant, origin)
                self.assertEqual(info["grouped"], grouped)
                self.assertEqual(info["build"], number)

    def test_build_order_is_monotonic_for_official_variants(self) -> None:
        b1 = v.derive_build("2.210.0-beta.1")["build"]
        b2 = v.derive_build("2.210.0-beta.2")["build"]
        b98 = v.derive_build("2.210.0-beta.98")["build"]
        stable = v.derive_build("2.210.0")["build"]
        patch_beta = v.derive_build("2.210.1-beta.1")["build"]
        self.assertLess(b1, b2)
        self.assertLess(b2, b98)
        self.assertLess(b98, stable)
        self.assertLess(stable, patch_beta)

    def test_rejects_undefined_boundaries(self) -> None:
        for value in [
            "2.210.0-beta.0",
            "2.210.0-beta.01",
            "2.210.0-beta.99",
            "2.210.0-rc.1",
            "2.210.10",
            "2.199.0",
            "2.300.0",
            "3.0.0",
            "2.210",
        ]:
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    v.derive_build(value)

    def test_pep440_and_msix_mapping(self) -> None:
        self.assertEqual(v.pep440("2.210.0-beta.1"), "2.210.0b1")
        self.assertEqual(v.pep440("2.210.0"), "2.210.0")
        self.assertEqual(v.msix_numeric("2.210.0"), "2.210.0.0")
        with self.assertRaises(ValueError):
            v.msix_numeric("2.210.0-beta.1")

    def test_canonical_roundtrip(self) -> None:
        tmp = Path(self.id().replace(".", "_") + ".json")
        try:
            v.write_product_version("2.210.0-beta.1", tmp)
            self.assertEqual(v.load_product_version(tmp), "2.210.0-beta.1")
            with self.assertRaises(ValueError):
                v.write_product_version("2.210.0-beta.1 ", tmp)
        finally:
            tmp.unlink(missing_ok=True)


if __name__ == "__main__":
    unittest.main(verbosity=2)
