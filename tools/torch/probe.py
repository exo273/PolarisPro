# Copyright (c) 2026 Raimundo Gonzalez.
# SPDX-License-Identifier: GPL-3.0-only
# Que operaciones de PyTorch MPS llegan al plugin (ejecutar con POLARIS_MPS_LOG=1).
import sys, torch
dev = torch.device("mps")
def sync(): torch.mps.synchronize()
ops = {
  "mm NN":            lambda: torch.randn(2048,2048,device=dev) @ torch.randn(2048,2048,device=dev),
  "mm NT (x@W.T)":    lambda: torch.randn(2048,2048,device=dev) @ torch.randn(2048,2048,device=dev).t(),
  "nn.Linear":        lambda: torch.nn.Linear(2048,2048).to(dev)(torch.randn(2048,2048,device=dev)),
  "bmm":              lambda: torch.bmm(torch.randn(8,512,512,device=dev), torch.randn(8,512,512,device=dev)),
  "conv2d 3x3 C128":  lambda: torch.nn.functional.conv2d(torch.randn(1,128,56,56,device=dev), torch.randn(128,128,3,3,device=dev), padding=1),
}
for name, f in ops.items():
    print(f"### {name}", file=sys.stderr, flush=True)
    f(); sync()
