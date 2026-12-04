#!/usr/bin/env python3
"""Check workspace dependency boundaries and the pinned Oniguruma corpus."""
import hashlib
import json
from pathlib import Path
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


def check_dependencies():
    metadata = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--locked', '--offline', '--format-version', '1', '--no-deps'],
        cwd=ROOT,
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


def check_oniguruma_corpus():
    vendor = ROOT / 'vendor/fancy-regex'
    relative = 'tests/oniguruma/test_utf8.c'
    upstream = json.loads((vendor / 'UPSTREAM.json').read_text())
    expected = upstream['upstream_files'][relative]['sha']
    path = vendor / relative
    if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        return [f'{path.relative_to(ROOT)}: corpus differs from the pinned upstream file']
    return []


def main():
    errors = check_dependencies() + check_oniguruma_corpus()
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
