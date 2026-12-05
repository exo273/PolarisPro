# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Correccion de PyTorch MPS (con o sin el plugin) contra CPU en float64.
import torch
torch.manual_seed(0)
dev = torch.device("mps")
def rel(a, b): return ((a.cpu().double() - b).abs().max() / (1 + b.abs().max())).item()
fails = 0
def check(name, f_mps, f_ref, tol=1e-4):
    global fails
    e = rel(f_mps(), f_ref()); ok = e < tol; fails += not ok
    print(f"{'OK  ' if ok else 'FAIL'} {name:40s} err={e:.1e}")
for (m, n, k) in [(2048, 2048, 2048), (1000, 777, 513), (4096, 1024, 4096), (300, 517, 131)]:
    A, B = torch.randn(m, k), torch.randn(k, n)
    check(f"mm {m}x{k} @ {k}x{n}", lambda: A.to(dev) @ B.to(dev), lambda: A.double() @ B.double())
    Bt = torch.randn(n, k)
    check(f"mm A @ B.T ({m},{n},{k})", lambda: A.to(dev) @ Bt.to(dev).t(), lambda: A.double() @ Bt.double().t())
    At = torch.randn(k, m)
    check(f"mm A.T @ B ({m},{n},{k})", lambda: At.to(dev).t() @ B.to(dev), lambda: At.double().t() @ B.double())
    lw, lb, x = torch.randn(n, k) * 0.05, torch.randn(n), torch.randn(m, k)
    lin = torch.nn.Linear(k, n).to(dev)
    with torch.no_grad(): lin.weight.copy_(lw.to(dev)); lin.bias.copy_(lb.to(dev))
    check(f"Linear {k}->{n} batch {m}", lambda: lin(x.to(dev)).detach(), lambda: torch.nn.functional.linear(x.double(), lw.double(), lb.double()))
X, Y = torch.randn(6, 700, 300), torch.randn(6, 300, 900)
check("bmm 6x700x300 @ 6x300x900", lambda: torch.bmm(X.to(dev), Y.to(dev)), lambda: torch.bmm(X.double(), Y.double()))
q, kk = torch.randn(4, 8, 512, 64), torch.randn(4, 8, 512, 64)
check("atencion q @ k^T (4,8,512,64)", lambda: q.to(dev) @ kk.to(dev).transpose(-1, -2), lambda: q.double() @ kk.double().transpose(-1, -2))
# gradientes (usa TN y NT en backward)
W0 = torch.randn(1024, 2048); x0 = torch.randn(4096, 2048)
def grads(device, dt):
    W = W0.to(device, dt).requires_grad_(); x = x0.to(device, dt).requires_grad_()
    (x @ W.t()).pow(2).sum().backward(); return W.grad, x.grad
gw, gx = grads(dev, torch.float32); rw, rx = grads("cpu", torch.float64)
for nm, a, b in [("grad W (Linear backward)", gw, rw), ("grad x (Linear backward)", gx, rx)]:
    e = rel(a, b); ok = e < 1e-4; fails += not ok; print(f"{'OK  ' if ok else 'FAIL'} {nm:40s} err={e:.1e}")
for C in [64, 128, 256]:
    x, w = torch.randn(2, C, 30, 28), torch.randn(C, C, 3, 3) * 0.1
    check(f"conv2d 3x3 C{C} 30x28", lambda: torch.nn.functional.conv2d(x.to(dev), w.to(dev), padding=1), lambda: torch.nn.functional.conv2d(x.double(), w.double(), padding=1))
print("todos los casos OK" if not fails else f"{fails} casos FALLARON")
