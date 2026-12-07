import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
REVIEW = ROOT / 'scripts/revisar-linux.sh'

class ReviewCpRecovery(unittest.TestCase):
    def run_review(self, state, report=None):
        with tempfile.TemporaryDirectory() as tmp:
            r = pathlib.Path(tmp)
            card = r / 'post-real/0000-02-00.0'
            card.mkdir(parents=True)
            (r / 'resumen.txt').write_text('post-real: OK\nfin: sin reiniciar 00:00:00\n')
            (r / 'sistema.txt').write_text(state)
            (card / 'post-resumen.txt').write_text('modo: REAL\nerrores de acceso: 0\n')
            if report is not None:
                (card / 'gfx-resumen.txt').write_text(report)
            return subprocess.run(['bash', str(REVIEW), str(r)], cwd=ROOT,
                                  capture_output=True, text=True)

    def test_missing_report_cannot_pass(self):
        p = self.run_review('recuperar_cp: 1\n')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('sin gfx-resumen.txt', p.stdout)

    def test_requested_failed_recovery_cannot_pass(self):
        p = self.run_review('recuperar_cp: 1\n', 'gfx-Z: FALLA (sin fence)\n')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('se pidió --recuperar-cp y Z no pasó', p.stdout)

    def test_complete_recovery_passes(self):
        p = self.run_review('recuperar_cp: 1\n', 'gfx-Z: OK (CP recuperado)\n')
        self.assertEqual(p.returncode, 0, p.stdout[:300] + p.stderr[:300])

if __name__ == '__main__':
    unittest.main()
