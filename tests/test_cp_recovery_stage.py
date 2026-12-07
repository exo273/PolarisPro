"""Contrato de Z: solo el modo explícito y una prueba que no se puede omitir."""
import pathlib
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
LAUNCH = ROOT / 'tools/polaris-linux.sh'
REVIEW = ROOT / 'scripts/revisar-linux.sh'
POST = ROOT / 'crates/polaris-linux/src/bin/polaris-post.rs'


class CpRecoveryStage(unittest.TestCase):
    def test_flag_is_isolated_and_propagated(self):
        s = LAUNCH.read_text()
        self.assertIn('--recuperar-cp) recuperar_cp=1 ;;', s)
        self.assertIn('export POLARIS_RECUPERAR_CP="$recuperar_cp"', s)
        self.assertIn('--setenv=POLARIS_RECUPERAR_CP="$recuperar_cp"', s)
        self.assertIn('echo "recuperar_cp: $recuperar_cp"', s)
        self.assertNotIn('recuperar_cp=1', next(l for l in s.splitlines() if '--fase5-completa)' in l))
        for skip in ('--sin-vfio', '--sin-post'):
            p = subprocess.run(['bash', str(LAUNCH), '--recuperar-cp', skip],
                               cwd=ROOT, text=True, capture_output=True)
            self.assertEqual(p.returncode, 2, f'{p.stdout[:300]}\n{p.stderr[:300]}')

    def test_recovery_cannot_mix_with_existing_gpu_stages(self):
        for other in ('--recuperar', '--kcq', '--kcq2', '--fase5-completa', '--carga-gfx=1'):
            with self.subTest(other=other):
                p = subprocess.run(['bash', str(LAUNCH), '--recuperar-cp', other],
                                   cwd=ROOT, text=True, capture_output=True)
                self.assertEqual(p.returncode, 2, f'{p.stdout[:300]}\n{p.stderr[:300]}')

    def test_post_has_control_and_persists_status_before_risk(self):
        s = POST.read_text()
        self.assertIn('"POLARIS_RECUPERAR_CP"', s)
        self.assertIn('gfx-Z: EMPEZADA', s)
        self.assertIn('gfx-Z: OK', s)
        self.assertIn('gfx-Z: FALLA', s)
        self.assertIn('probe_cp_soft_reset', s)
        self.assertIn('full_reset_and_bring_up', s)
        self.assertIn('gfx-Z: OK', REVIEW.read_text())


if __name__ == '__main__':
    unittest.main()
