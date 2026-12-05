# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# GEMM por lotes (atencion) en PyTorch MPS para calibrar la politica del plugin.
import time, statistics, torch
dev = torch.device("mps"); sync = torch.mps.synchronize
cases = [  # (lote, M, N, K, transB)
  (96,512,512,64,True),(96,512,64,512,False),(96,64,512,512,False),(96,512,64,512,True),
  (32,1024,1024,64,True),(32,1024,64,1024,False),(8,512,512,512,False),(16,256,256,256,False),(64,128,128,128,False)]
with torch.no_grad():
    for (bt, m, n, k, tb) in cases:
        a = torch.randn(bt, m, k, device=dev)
        b = torch.randn(bt, n, k, device=dev).transpose(-1, -2) if tb else torch.randn(bt, k, n, device=dev)
        for _ in range(3): a @ b
        sync(); ts = []
        for _ in range(5):
            t0 = time.perf_counter()
            for _ in range(30): a @ b
            sync(); ts.append((time.perf_counter() - t0) / 30)
        t = statistics.median(ts)
        print(f"{bt:3d}x {m:5d} {n:5d} {k:5d} tB={int(tb)} {t*1e3:8.3f} ms {2*bt*m*n*k/t/1e12:5.2f} TF", flush=True)
