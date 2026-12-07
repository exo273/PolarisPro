"""Contrato de ZK: flag aislado, prueba persistida y revisión que no se salta."""
import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
LAUNCH = ROOT / 'tools/polaris-linux.sh'
REVIEW = ROOT / 'scripts/revisar-linux.sh'
POST = ROOT / 'crates/polaris-linux/src/bin/polaris-post.rs'


class KcqRecoveryStage(unittest.TestCase):
    def test_flag_is_propagated(self):
        s = LAUNCH.read_text()
        self.assertIn('--recuperar-kcq) recuperar_kcq=1 ;;', s)
        self.assertIn('export POLARIS_RECUPERAR_KCQ="$recuperar_kcq"', s)
        self.assertIn('--setenv=POLARIS_RECUPERAR_KCQ="$recuperar_kcq"', s)
        self.assertIn('echo "recuperar_kcq: $recuperar_kcq"', s)
        self.assertNotIn('recuperar_kcq=1', next(l for l in s.splitlines() if '--fase5-completa)' in l))

    def test_runs_alone_and_needs_vfio_and_real_post(self):
        others = ('--recuperar', '--recuperar-cp', '--kcq', '--kcq2', '--fase5-completa',
                  '--fallos', '--tlb', '--vmid-sweep', '--vmid1', '--carga-gfx=1',
                  '--sin-vfio', '--sin-post')
        for other in others:
            with self.subTest(other=other):
                p = subprocess.run(['bash', str(LAUNCH), '--recuperar-kcq', other],
                                   cwd=ROOT, text=True, capture_output=True)
                self.assertEqual(p.returncode, 2, f'{p.stdout[:300]}\n{p.stderr[:300]}')

    def test_post_keeps_host_pages_until_the_bus_reset(self):
        s = POST.read_text()
        self.assertIn('"POLARIS_RECUPERAR_KCQ"', s)
        self.assertIn('gfx-ZK: EMPEZADA', s)
        self.assertIn('kiq_reset_queues', s)
        self.assertIn('kcq_bus_stage', s)
        self.assertIn('Ok(report) if !recover =>', s)


class ReviewKcqRecovery(unittest.TestCase):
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
        p = self.run_review('recuperar_kcq: 1\n')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('sin gfx-resumen.txt', p.stdout)

    def test_pending_without_bus_reset_cannot_pass(self):
        p = self.run_review('recuperar_kcq: 1\n', 'gfx-ZK: PENDIENTE (falta el reset del bus; x)\n')
        self.assertNotEqual(p.returncode, 0)
        self.assertIn('se pidió --recuperar-kcq y ZK no pasó', p.stdout)

    def test_complete_recovery_passes(self):
        p = self.run_review('recuperar_kcq: 1\n', 'gfx-ZK: OK (KCQ descartada; bus: OK)\n')
        self.assertEqual(p.returncode, 0, p.stdout[:300] + p.stderr[:300])


if __name__ == '__main__':
    unittest.main()
