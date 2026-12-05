#!/usr/bin/env python3
"""Check project invariants that hosted CI enforces on every change.

- workspace dependency boundaries
- the vendored fancy-regex tree matches its pinned upstream files and patch
- regex-automata is at least the version the vendored patch needs
- toolchain and reference-Vim pins agree across CI, Docker and scripts
- every script outside the CI manifest is registered with how it runs
"""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys


ROOT = Path(__file__).resolve().parent.parent
WORKSPACE_EDGES = {
    'rv-core': set(),
    'rv-regex': {'rv-core'},
    'rv-engine': {'rv-core', 'rv-regex'},
    'rv-ex': {'rv-engine'},
    'rv-view': {'rv-core', 'rv-engine'},
    'rv-tui': {'rv-view'},
    'rv-syntax': {'rv-core'},
    'rv-lsp': {'rv-core'},
    'rv-script': {'rv-engine'},
    'rust-vim': {'rv-core', 'rv-regex', 'rv-engine', 'rv-ex', 'rv-view',
                 'rv-tui', 'rv-syntax', 'rv-lsp', 'rv-script'},
}
TEST_ONLY_EDGES = {'rv-ex': {'rv-core'}, 'rv-tui': {'rv-engine'}}
DEPENDENCY_OWNERS = {'ropey': 'rv-core', 'tokio': 'rust-vim'}
VENDOR = 'vendor/fancy-regex'
VENDOR_BOOKKEEPING = {'UPSTREAM.json', 'RUST_VIM_PATCH.md'}
MIN_REGEX_AUTOMATA = (0, 4, 18)
# (file, regex whose first group is the pinned value, pin name)
PINS = [
    ('.github/workflows/ci.yml', r'rustup toolchain install (\S+) ', 'stable'),
    ('.github/workflows/ci.yml', r'rustup default (\S+)', 'stable'),
    ('Dockerfile', r'FROM rust:([0-9.]+)-', 'stable'),
    ('.github/workflows/fuzz.yml', r'rustup toolchain install (nightly-\S+)', 'nightly'),
    ('.github/workflows/fuzz.yml', r'cargo \+(nightly-\S+) install', 'nightly'),
    ('scripts/fuzz.py', r"toolchain = '(nightly-[^']+)'", 'nightly'),
    ('Dockerfile', r'vim/archive/refs/tags/v([0-9.]+)\.tar', 'vim'),
    ('scripts/check-vim-reference.py', r"startswith\('VIM - Vi IMproved ([0-9.]+) '\)", 'vim-major'),
    ('scripts/check-vim-reference.py', r"Included patches: 1-([0-9]+)", 'vim-patch'),
]
RUNNER_ROLES = {'gate', 'helper', 'generator', 'rust-test'}
REASON_ROLES = {'hand-run', 'unscheduled'}


def check_dependencies(root):
    metadata = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--locked', '--offline', '--format-version', '1', '--no-deps'],
        cwd=root,
    ))
    packages = metadata['packages']
    members = {package['name'] for package in packages}
    errors = [
        f'{name}: missing workspace dependency policy'
        for name in sorted(members - WORKSPACE_EDGES.keys())
    ]
    for package in packages:
        name = package['name']
        allowed = WORKSPACE_EDGES.get(name, set())
        for dependency in package['dependencies']:
            target = dependency['name']
            if target in members and target not in allowed:
                test_only = dependency['kind'] == 'dev' and target in TEST_ONLY_EDGES.get(name, ())
                if not test_only:
                    errors.append(f'{name} -> {target}: forbidden workspace dependency')
            owner = DEPENDENCY_OWNERS.get(target)
            if owner is not None and name != owner:
                errors.append(f'{name} -> {target}: direct dependency belongs in {owner}')
    return errors


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_vendor(root):
    """Every vendored file is the pinned upstream file or the recorded patch."""
    vendor = root / VENDOR
    upstream = json.loads((vendor / 'UPSTREAM.json').read_text())
    patched = upstream['patched_files']
    optional = upstream.get('optional_files', {})
    errors = []
    present = {
        str(path.relative_to(vendor)) for path in vendor.rglob('*') if path.is_file()
        and '__pycache__' not in path.parts
    }
    for relative, meta in upstream['upstream_files'].items():
        path = vendor / relative
        if relative in optional:
            if path.is_file() and sha256(path) not in (meta['sha'], optional[relative]['local_sha256']):
                errors.append(f'{VENDOR}/{relative}: differs from upstream and the recorded local copy')
            continue
        if not path.is_file():
            errors.append(f'{VENDOR}/{relative}: missing pinned upstream file')
            continue
        expected = patched[relative]['patched_sha256'] if relative in patched else meta['sha']
        if sha256(path) != expected:
            what = 'the recorded rust-vim patch' if relative in patched else 'the pinned upstream file'
            errors.append(f'{VENDOR}/{relative}: differs from {what}; record any change in UPSTREAM.json')
    for relative in sorted(present - set(upstream['upstream_files']) - VENDOR_BOOKKEEPING):
        errors.append(f'{VENDOR}/{relative}: file not in the pinned upstream crate')
    return errors


def lock_versions(lock_text, name):
    pattern = re.compile(r'\[\[package\]\]\nname = "' + re.escape(name) + r'"\nversion = "([^"]+)"')
    return [tuple(int(part) for part in version.split('.')[:3]) for version in pattern.findall(lock_text)]


def check_regex_automata(root):
    errors = []
    for lock in ('Cargo.lock', f'{VENDOR}/Cargo.lock'):
        versions = lock_versions((root / lock).read_text(), 'regex-automata')
        if not versions:
            errors.append(f'{lock}: regex-automata not locked')
        for version in versions:
            if version < MIN_REGEX_AUTOMATA:
                wanted = '.'.join(map(str, MIN_REGEX_AUTOMATA))
                errors.append(f'{lock}: regex-automata {".".join(map(str, version))} < {wanted} '
                              '(needed by the vendored pool_capacity patch)')
    return errors


def check_pins(root):
    errors = []
    seen = {}
    for relative, pattern, name in PINS:
        match = re.search(pattern, (root / relative).read_text())
        if match is None:
            errors.append(f'{relative}: {name} pin not found')
            continue
        seen.setdefault(name, []).append((relative, match.group(1)))
    vim = seen.get('vim', [])
    if vim:
        version = vim[0][1]
        seen.setdefault('vim-major', []).append((vim[0][0], version.rsplit('.', 1)[0]))
        seen.setdefault('vim-patch', []).append((vim[0][0], str(int(version.rsplit('.', 1)[1]))))
    for name, values in seen.items():
        if len({value for _, value in values}) > 1:
            listed = ', '.join(f'{relative}={value}' for relative, value in values)
            errors.append(f'{name} pins disagree: {listed}')
    return errors


def check_script_registry(root):
    manifest = {command[0] for command in json.loads((root / 'scripts/ci-tests.json').read_text())}
    registry = json.loads((root / 'scripts/ci-unlisted.json').read_text())['scripts']
    scripts = {f'scripts/{path.name}' for path in (root / 'scripts').glob('*.py')}
    errors = [
        f'{script}: not in scripts/ci-tests.json and not registered in scripts/ci-unlisted.json'
        for script in sorted(scripts - manifest - registry.keys())
    ]
    for script, entry in sorted(registry.items()):
        if script not in scripts:
            errors.append(f'scripts/ci-unlisted.json: {script} does not exist')
        if script in manifest:
            errors.append(f'scripts/ci-unlisted.json: {script} is also in scripts/ci-tests.json')
        role = entry.get('role')
        if role in RUNNER_ROLES:
            runner = root / entry.get('runner', '')
            name = Path(script).name
            module = Path(script).stem
            if not entry.get('runner') or not runner.is_file():
                errors.append(f'scripts/ci-unlisted.json: {script} runner {entry.get("runner")} missing')
            elif name not in runner.read_text() and module not in runner.read_text():
                errors.append(f'scripts/ci-unlisted.json: {entry["runner"]} does not reference {script}')
        elif role in REASON_ROLES:
            if not entry.get('reason', '').strip():
                errors.append(f'scripts/ci-unlisted.json: {script} ({role}) needs a reason')
        else:
            errors.append(f'scripts/ci-unlisted.json: {script} has unknown role {role!r}')
    return errors


def check(root=ROOT, dependencies=True):
    errors = check_dependencies(root) if dependencies else []
    return (errors + check_vendor(root) + check_regex_automata(root)
            + check_pins(root) + check_script_registry(root))


def main():
    errors = check()
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
