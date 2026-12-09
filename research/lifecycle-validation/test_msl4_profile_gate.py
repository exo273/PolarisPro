# SPDX-License-Identifier: GPL-3.0-only
import os
from pathlib import Path
import subprocess
import sys
import unittest

GATE = Path(__file__).with_name('msl4_profile_gate.py')


class ProfileGateTests(unittest.TestCase):
    def test_reference_and_both_single_feature_negatives(self):
        result = subprocess.run(
            [sys.executable, '-B', str(GATE), os.environ['M2V_CHECKOUT']],
            capture_output=True, text=True, timeout=180,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn('ACEPTADO: AIR y metallib producen SPIR-V idéntico', result.stdout)
        for feature in ('bufferDeviceAddress', 'shaderInt64'):
            for fmt in ('AIR', 'metallib'):
                self.assertIn(f'RECHAZADO: {fmt}, solo {feature}=false', result.stdout)

    def test_wrong_checkout_does_not_report_success(self):
        result = subprocess.run(
            [sys.executable, '-B', str(GATE), str(GATE.parents[2])],
            capture_output=True, text=True, timeout=10,
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('revisión upstream incorrecta', result.stderr)
        self.assertNotIn('ACEPTADO', result.stdout)


if __name__ == '__main__':
    unittest.main()
