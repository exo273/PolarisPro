# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# GEMM NN en PyTorch MPS para calibrar la politica del plugin (tiempo de GPU via pared).
import sys, time, statistics, torch
dev = torch.device("mps"); sync = torch.mps.synchronize
shapes = [(m, n, k) for (m, n, k) in [
    (512,512,512),(768,768,768),(1024,1024,1024),(2048,2048,2048),(4096,4096,4096),
    (4096,768,768),(4096,768,3072),(4096,3072,768),(4096,2304,768),(768,768,4096),
    (512,64,512),(512,512,64),(64,512,512),(2048,4096,1024),(8192,4096,1024),(256,256,256),(1024,4096,1024)]]
with torch.no_grad():
    for (m, n, k) in shapes:
        a, b = torch.randn(m, k, device=dev), torch.randn(k, n, device=dev)
        for _ in range(3): a @ b
        sync(); t0 = time.perf_counter(); a @ b; sync(); t1 = time.perf_counter() - t0
        reps = max(5, min(300, int(0.5 / max(t1, 1e-5)))); ts = []
        for _ in range(5):
            t0 = time.perf_counter()
            for _ in range(reps): a @ b
            sync(); ts.append((time.perf_counter() - t0) / reps)
        t = statistics.median(ts)
        print(f"{m:5d} {n:5d} {k:5d} {t*1e3:8.3f} ms {2*m*n*k/t/1e12:5.2f} TF", flush=True)
