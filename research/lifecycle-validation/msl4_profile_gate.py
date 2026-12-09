#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

REVISION = 'd7c5030cf2ebe4794d7955c94d211b5971faf8f4'
PROFILE = 'crates/metal2vulkan-validation/profiles/gate-lavapipe-x86_64.json'
SOURCE = Path(__file__).resolve().parents[1] / 'shaders' / 'increment.metal'
FEATURES = {
    'bufferDeviceAddress': 'VkPhysicalDeviceVulkan12Features',
    'shaderInt64': 'VkPhysicalDeviceFeatures',
}


def run(args, *, env=None, expected=0):
    result = subprocess.run(args, env=env, text=True, capture_output=True, timeout=45)
    if result.returncode != expected:
        raise ValueError(f'{args[0]}: salida {result.returncode}, se esperaba {expected}\n'
                         f'{result.stdout}{result.stderr}'.rstrip())
    return result.stdout + result.stderr


def check(upstream, work):
    revision = run(['git', '-C', upstream, 'rev-parse', 'HEAD']).strip()
    if revision != REVISION:
        raise ValueError(f'revisión upstream incorrecta: {revision}; se esperaba {REVISION}')
    cli = upstream / 'target/debug/metal2vulkan'
    if not os.access(cli, os.X_OK):
        raise ValueError(f'falta el CLI compilado: {cli}')
    if not shutil.which('spirv-val'):
        raise ValueError('falta spirv-val en PATH')

    profile_path = upstream / PROFILE
    profile = json.loads(profile_path.read_text(encoding='utf-8'))
    feature_structs = profile['capabilities']['device']['features']
    for feature, struct in FEATURES.items():
        locations = [name for name, fields in feature_structs.items() if feature in fields]
        if locations != [struct] or feature_structs[struct][feature] is not True:
            raise ValueError(f'perfil de referencia inesperado para {feature}: {locations}')

    env = dict(os.environ, METAL2VULKAN_REPRO_DIR=str(work / 'repros'))
    env['METAL2VULKAN_SPIRV_VAL'] = str(shutil.which('spirv-val'))
    air, lib = work / 'increment.air', work / 'increment.metallib'
    run(['xcrun', '-sdk', 'macosx', 'metal', '-std=metal4.0', '-c', SOURCE, '-o', air])
    run(['xcrun', '-sdk', 'macosx', 'metallib', air, '-o', lib])
    inputs = {'AIR': air, 'metallib': lib}
    outputs = {}
    for fmt, source in inputs.items():
        output = work / f'{fmt}.spv'
        run([cli, source, output, '--profile', profile_path, '--function', 'increment'], env=env)
        run(['spirv-val', '--target-env', 'vulkan1.3', output])
        outputs[fmt] = output.read_bytes()
    if outputs['AIR'] != outputs['metallib']:
        raise ValueError('AIR y metallib generaron SPIR-V distinto')
    print('ACEPTADO: AIR y metallib producen SPIR-V idéntico (Vulkan 1.3)')
    print(f'SHA-256: {hashlib.sha256(outputs["AIR"]).hexdigest()}')

    for feature, struct in FEATURES.items():
        reduced = copy.deepcopy(profile)
        reduced['capabilities']['device']['features'][struct][feature] = False
        reduced_path = work / f'{feature}.json'
        reduced_path.write_text(json.dumps(reduced), encoding='utf-8')
        for fmt, source in inputs.items():
            output = work / f'{fmt}-{feature}.spv'
            diagnostic = run([cli, source, output, '--profile', reduced_path,
                              '--function', 'increment'], env=env, expected=2)
            if (output.exists() or 'FALLBACK (profile refused)' not in diagnostic
                    or 'unsupported: IdentityDomains' not in diagnostic
                    or 'Feature(BufferDeviceAddress), Feature(ShaderInt64)' not in diagnostic):
                raise ValueError(f'{fmt}/{feature}: rechazo inesperado\n{diagnostic}')
            print(f'RECHAZADO: {fmt}, solo {feature}=false (IdentityDomains; sin SPIR-V)')
    print('OK: admisión de perfiles con Metal -std=metal4.0; ningún shader ejecutado')


def main():
    parser = argparse.ArgumentParser(description='Valida la admisión de un kernel MSL 4 sin GPU.')
    parser.add_argument('checkout', type=Path, help='checkout compilado de steelbrain/metal2vulkan')
    args = parser.parse_args()
    scratch = Path.home() / '.hermes/cache/scratch'
    try:
        with TemporaryDirectory(prefix='polaris-msl4-', dir=scratch if scratch.is_dir() else None) as temp:
            check(args.checkout.resolve(), Path(temp).resolve())
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as exc:
        print(f'FALLA: {exc}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
