# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Rendimiento de PyTorch MPS: operaciones sueltas y pasos completos de modelos.
# Tiempo de pared con torch.mps.synchronize(); mediana de varias repeticiones.
import sys, time, statistics, torch, torch.nn as nn
torch.manual_seed(0)
dev = torch.device("mps")
sync = torch.mps.synchronize
only = sys.argv[1] if len(sys.argv) > 1 else None

def bench(name, fn, flops=None, reps=None, warm=3):
    if only and only not in name: return
    for _ in range(warm): fn()
    sync()
    # repeticiones para ~1 s
    t0 = time.perf_counter(); fn(); sync(); t1 = time.perf_counter() - t0
    reps = reps or max(5, min(200, int(1.0 / max(t1, 1e-4))))
    ts = []
    for _ in range(5):
        t0 = time.perf_counter()
        for _ in range(reps): fn()
        sync(); ts.append((time.perf_counter() - t0) / reps)
    t = statistics.median(ts)
    extra = f"  {flops / t / 1e12:5.2f} TFLOPS" if flops else ""
    print(f"{name:44s} {t * 1e3:9.3f} ms{extra}", flush=True)

with torch.no_grad():
    for n in [1024, 2048, 4096]:
        a, b = torch.randn(n, n, device=dev), torch.randn(n, n, device=dev)
        bench(f"mm NN {n}", lambda: a @ b, 2 * n ** 3)
        bench(f"mm NT {n} (x @ W.T)", lambda: a @ b.t(), 2 * n ** 3)
        bench(f"mm TN {n} (x.T @ W)", lambda: a.t() @ b, 2 * n ** 3)
    for (bt, i, o) in [(4096, 4096, 4096), (8192, 1024, 4096), (2048, 768, 3072)]:
        lin = nn.Linear(i, o).to(dev); x = torch.randn(bt, i, device=dev)
        bench(f"Linear {i}->{o} batch {bt}", lambda: lin(x), 2 * bt * i * o)

# MLP: paso de entrenamiento completo (forward + backward + SGD)
def mlp_step(d, h, bt):
    m = nn.Sequential(nn.Linear(d, h), nn.GELU(), nn.Linear(h, h), nn.GELU(), nn.Linear(h, d)).to(dev)
    opt = torch.optim.SGD(m.parameters(), lr=1e-3)
    x = torch.randn(bt, d, device=dev)
    def step():
        opt.zero_grad(set_to_none=True)
        m(x).pow(2).mean().backward()
        opt.step()
    flops = 6 * bt * (d * h + h * h + h * d)
    return step, flops
s, f = mlp_step(1024, 4096, 2048); bench("MLP 1024-4096-4096-1024 b2048 train step", s, f)
s, f = mlp_step(2048, 8192, 1024); bench("MLP 2048-8192-8192-2048 b1024 train step", s, f)

# bloque transformer (estilo GPT, d=768, 12 cabezas, seq 512, lote 8)
class Block(nn.Module):
    def __init__(s, d, h):
        super().__init__(); s.h = h
        s.ln1, s.ln2 = nn.LayerNorm(d), nn.LayerNorm(d)
        s.qkv, s.proj = nn.Linear(d, 3 * d), nn.Linear(d, d)
        s.fc1, s.fc2 = nn.Linear(d, 4 * d), nn.Linear(4 * d, d)
    def forward(s, x):
        B, T, D = x.shape
        q, k, v = s.qkv(s.ln1(x)).split(D, dim=2)
        q, k, v = [t.view(B, T, s.h, D // s.h).transpose(1, 2) for t in (q, k, v)]
        att = (q @ k.transpose(-2, -1)) * (D // s.h) ** -0.5
        y = att.softmax(-1) @ v
        x = x + s.proj(y.transpose(1, 2).reshape(B, T, D))
        return x + s.fc2(nn.functional.gelu(s.fc1(s.ln2(x))))
blk = nn.Sequential(*[Block(768, 12) for _ in range(4)]).to(dev)
xt = torch.randn(8, 512, 768, device=dev)
with torch.no_grad():
    bench("Transformer 4x(d768,h12) seq512 b8 inferencia", lambda: blk(xt))
opt = torch.optim.SGD(blk.parameters(), lr=1e-4)
def tstep():
    opt.zero_grad(set_to_none=True); blk(xt).pow(2).mean().backward(); opt.step()
bench("Transformer 4x(d768,h12) seq512 b8 train step", tstep)

# CNN estilo VGG (3x3, C>=128 en la mayor parte)
cnn = nn.Sequential(
    nn.Conv2d(3, 64, 3, padding=1), nn.ReLU(), nn.Conv2d(64, 128, 3, padding=1), nn.ReLU(), nn.MaxPool2d(2),
    nn.Conv2d(128, 128, 3, padding=1), nn.ReLU(), nn.Conv2d(128, 256, 3, padding=1), nn.ReLU(), nn.MaxPool2d(2),
    nn.Conv2d(256, 256, 3, padding=1), nn.ReLU(), nn.Conv2d(256, 256, 3, padding=1), nn.ReLU(), nn.MaxPool2d(2),
    nn.Flatten(), nn.Linear(256 * 14 * 14, 1024), nn.ReLU(), nn.Linear(1024, 100)).to(dev)
xc = torch.randn(8, 3, 112, 112, device=dev)
with torch.no_grad():
    bench("CNN VGG-like 112x112 b8 inferencia", lambda: cnn(xc))
