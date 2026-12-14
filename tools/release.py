"""Build the public Windows ZIP. Never add the documentation database to it."""
from hashlib import file_digest
from importlib.metadata import distribution
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile
import json
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
PREFIX = 'Unity Manual/'
READER = ROOT / 'target/public/release/unity-manual.exe'
IMPORTER = ROOT / 'target/release-tools/Import Manual.exe'
PUBLIC = ROOT / 'target/releases/Unity-Manual-Windows-x64.zip'
PERSONAL = ROOT / 'Unity-Manual-6.5-Offline-Windows-x64.zip'


def text(path):
    return Path(path).read_text(encoding='utf-8-sig').strip()


def reader_notices():
    data = json.loads(subprocess.check_output([
        'cargo', 'metadata', '--locked', '--offline', '--format-version', '1',
        '--filter-platform', 'x86_64-pc-windows-gnullvm'], cwd=ROOT))
    packages = {p['id']: p for p in data['packages']}
    deps = {n['id']: n['deps'] for n in data['resolve']['nodes']}
    todo = [data['resolve']['root']]
    seen = set()
    while todo:
        pid = todo.pop()
        if pid not in seen:
            seen.add(pid)
            todo.extend(d['pkg'] for d in deps[pid]
                        if any(k['kind'] is None for k in d['dep_kinds']))
    seen.remove(data['resolve']['root'])
    lines = ['Reader dependencies. See also Fastframe-LICENSE.txt and Inter-LICENSE.txt.',
             'SQLite is in the public domain: https://sqlite.org/copyright.html']
    notices = {}
    for pid in sorted(seen, key=lambda i: (packages[i]['name'], packages[i]['version'])):
        p = packages[pid]
        name, version = p['name'], p['version']
        label = f'{name} {version}'
        source = p['repository'] if name.startswith('fastframe-') else f'https://crates.io/crates/{name}/{version}'
        lines.append(f"{label} | {p['license']} | {source}")
        folder = Path(p['manifest_path']).parent
        files = [f for f in folder.iterdir() if f.is_file() and f.name.upper().startswith(
            ('LICENSE', 'LICENCE', 'NOTICE', 'COPYING', 'UNLICENSE', 'COPYRIGHT'))]
        if name == 'fastframe-ui':
            files.append(folder / 'src/icon/lucide/LICENSE.txt')
        if name == 'epaint_default_fonts':
            files.extend((folder / 'fonts').glob('*.txt'))
        if name == 'option-ext':
            lines.append(f'Unmodified MPL-2.0 source: https://static.crates.io/crates/{name}/{name}-{version}.crate')
        for f in sorted(files):
            notices.setdefault(text(f), []).append(f'{label}: {f.name}')
    for body, labels in notices.items():
        lines.extend(['', ', '.join(labels), body])
    return '\n'.join(lines) + '\n'


def importer_notices():
    parts = [f'Python {sys.version.split()[0]}', text(Path(sys.base_prefix) / 'LICENSE.txt')]
    for name in ('lxml', 'Pillow', 'resvg-py', 'PyInstaller'):
        pkg = distribution(name)
        files = [f for f in pkg.files or () if f.name.upper().startswith(
            ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE')) and f.locate().is_file()]
        if not files:
            raise FileNotFoundError(f'No license for {name}')
        parts.append(f'{name} {pkg.version}')
        parts.extend(text(f.locate()) for f in sorted(files, key=str))
    return '\n\n'.join(parts) + '\n'


def build(*, personal=False):
    out = PERSONAL if personal else PUBLIC
    files = {'Unity Manual.exe': READER, 'README.md': ROOT / 'README.md',
             'LICENSE': ROOT / 'LICENSE',
             'Fastframe-LICENSE.txt': ROOT / 'licenses/Fastframe-LICENSE.txt',
             'Inter-LICENSE.txt': ROOT / 'licenses/Inter-LICENSE.txt'}
    files['Import Manual.exe'] = IMPORTER
    notes = {'Reader-Notices.txt': reader_notices(), 'Importer-Notices.txt': importer_notices()}
    if personal:
        files['Manual-6.5.db'] = ROOT / 'dist/Manual-6.5.db'
    out.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=ROOT / 'target') as tmp:
        archive = Path(tmp) / out.name
        with ZipFile(archive, 'w', ZIP_DEFLATED, compresslevel=2) as z:
            for name, source in files.items():
                z.write(source, PREFIX + name)
            for name, body in notes.items():
                z.writestr(PREFIX + name, body)
        with ZipFile(archive) as z:
            if z.namelist() != [PREFIX + n for n in (*files, *notes)]:
                raise ValueError('Unexpected archive contents')
            for name, source in files.items():
                with z.open(PREFIX + name) as entry, source.open('rb') as original:
                    if file_digest(entry, 'sha256').digest() != file_digest(original, 'sha256').digest():
                        raise ValueError(f'Archive mismatch: {name}')
            for name, body in notes.items():
                if z.read(PREFIX + name) != body.encode():
                    raise ValueError(f'Notice mismatch: {name}')
        archive.replace(out)
    with out.open('rb') as f:
        print(out, out.stat().st_size, 'bytes, SHA-256:', file_digest(f, 'sha256').hexdigest())


if __name__ == '__main__':
    build()
