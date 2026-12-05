# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# GEMM transpuestos (Linear forward = NT, backward de pesos = TN) en PyTorch MPS.
import time, statistics, torch
dev = torch.device("mps"); sync = torch.mps.synchronize
cases = [(m, n, k, ta, tb) for (m, n, k) in [(256,256,256),(512,512,512),(768,768,768),(1024,1024,1024),(2048,2048,2048),
          (4096,768,768),(4096,3072,768),(4096,768,3072),(768,3072,4096),(3072,768,4096),(512,512,4096),(64,1024,1024)]
         for (ta, tb) in [(False, True), (True, False)]]
with torch.no_grad():
    for (m, n, k, ta, tb) in cases:
        a = torch.randn(k, m, device=dev).t() if ta else torch.randn(m, k, device=dev)
        b = torch.randn(n, k, device=dev).t() if tb else torch.randn(k, n, device=dev)
        for _ in range(3): a @ b
        sync(); t0 = time.perf_counter(); a @ b; sync(); t1 = time.perf_counter() - t0
        reps = max(5, min(300, int(0.4 / max(t1, 1e-5)))); ts = []
        for _ in range(5):
            t0 = time.perf_counter()
            for _ in range(reps): a @ b
            sync(); ts.append((time.perf_counter() - t0) / reps)
        t = statistics.median(ts)
        print(f"{'TN' if ta else 'NT'} {m:5d} {n:5d} {k:5d} {t*1e3:8.3f} ms", flush=True)
