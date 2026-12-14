"""Windowless launcher and one-shot indexer for the native reader."""
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.request import urlopen
from zipfile import ZipFile, BadZipFile
import argparse
import hashlib
import re
import shutil
import sqlite3
import subprocess
import sys

import compact
import pack

ARCHIVE = 'UnityDocumentation.zip'
PACK = 'Manual-6.5.db'
VERSIONS = {'6.7': '6000.7', '6.6': '6000.6', '6.5': '6000.5', '6.3': '6000.3',
            '6.0': '6000.0', '2022.3': '2022.3'}
# Exact snapshots work offline. Unity republishes some series at the same URL.
SNAPSHOTS = {
    '6.7': 'aa1baed5abcd636faa76698fb3b5cf7a9210c6ccceb5959759b5d1d46157eb0e',
    '6.6': 'a4d61f8d8f259ebc0012c54316bde6bd12629a2226038f9115c8996c3e9cdfcf',
    '2022.3': '133382723c37bc5e821a9d5d7b6daf264ad7a5b168fb149518df1e18025f6079',
    '6.5': '7e62029507750b7b3fb266ee7d790274281b01304a0df01ee3d7fee8cbd748a1',
    '6.3': '7d90049c24bd012073eff48f672a0db4bc008533fe0a5cafb52175a8d4827cb0',
    '6.0': '21bd1a33c79bee0cfbde16e5ef3273f9d3ac0d86a5e46f90da9a75b9d2fbf4ca',
}
MAX_DOWNLOAD = 800_000_000


def filename(version):
    if version not in VERSIONS:
        raise ValueError('Unsupported Unity version.')
    return f'Manual-{version}.db'


def url(version):
    return f'https://cloudmedia-docs.unity3d.com/docscloudstorage/en/{VERSIONS[version]}/{ARCHIVE}'


def local_source(folder, source):
    if source is not None:
        return Path(source).resolve(strict=True)
    candidate = folder / ARCHIVE
    return candidate if candidate.is_file() else None


def verify(source, version='6.5', downloaded=False):
    size = source.stat().st_size
    if not 1_000_000 <= size <= MAX_DOWNLOAD:
        raise ValueError('Incomplete ZIP. Use the original English UnityDocumentation.zip.')
    with source.open('rb') as stream:
        digest = hashlib.file_digest(stream, 'sha256').hexdigest()
    known = next((v for v, d in SNAPSHOTS.items() if d == digest), None)
    if known and known != version:
        raise ValueError(f'This ZIP is for Unity {known}. Select Unity {known} instead of {version}.')
    if not downloaded and not known:
        raise ValueError('Unrecognized ZIP. Choose the supported English snapshot or download directly from Unity.')
    with ZipFile(source) as archive:
        if len(archive.infolist()) > 100_000 or sum(i.file_size for i in archive.infolist()) > 3_000_000_000:
            raise ValueError('Unexpected documentation archive size.')
        if pack.edition(archive) != version:
            raise ValueError(f'Expected the English Unity {version} archive.')
    return digest


def download(path, version):
    print('Connecting to Unity...', flush=True)
    address = url(version)
    with urlopen(address, timeout=45) as response, path.open('xb') as f:
        if response.url != address or response.status != 200:
            raise ValueError('Unexpected response from Unity. Try a local ZIP instead.')
        size = int(response.headers.get('Content-Length', 0))
        if not 1_000_000 <= size <= MAX_DOWNLOAD:
            raise ValueError('Unexpected download size. Try a local ZIP instead.')
        # The HTTPS origin supplies a transport checksum on single-part objects.
        checksum = hashlib.md5(usedforsecurity=False)
        etag = response.headers.get('ETag', '').strip('"').lower()
        previous = -1
        while True:
            if isinstance(sys.stdout, Progress):
                sys.stdout.check_cancelled()
            chunk = response.read1(64 * 1024)
            if not chunk:
                break
            if f.tell() + len(chunk) > size:
                raise ValueError('Download exceeded the announced size.')
            checksum.update(chunk)
            f.write(chunk)
            percent = f.tell() * 100 // size
            if previous != percent:
                print(f'Download {f.tell()} {size}', flush=True)
                previous = percent
        if f.tell() != size or (re.fullmatch('[a-f0-9]{32}', etag) and checksum.hexdigest() != etag):
            raise ValueError('The download was incomplete or damaged. Please try again.')


def validate(output, version, digest):
    db = sqlite3.connect(output.as_uri() + '?mode=ro', uri=True)
    try:
        if db.execute('PRAGMA user_version').fetchone() != (int(version.replace('.', '')),):
            raise ValueError('Incorrect library version.')
        pages = db.execute('SELECT count(*) FROM pages').fetchone()[0]
        if pages < 20000 or (version == '6.5' and digest == SNAPSHOTS[version] and pages != 45582):
            raise ValueError('Incomplete page index.')
        if not db.execute("SELECT 1 FROM pages WHERE path='Manual/UnityManual'").fetchone():
            raise ValueError('Missing manual home page.')
        if db.execute('SELECT path FROM toc EXCEPT SELECT path FROM pages LIMIT 1').fetchone():
            raise ValueError('A chapter is missing from the manual.')
        if db.execute('SELECT count(*) FROM media').fetchone()[0] < 1000:
            raise ValueError('Incomplete image collection.')
        if not db.execute("SELECT rowid FROM search WHERE search MATCH 'Rigidbody' LIMIT 1").fetchone():
            raise ValueError('Missing search index.')
        if db.execute('PRAGMA quick_check').fetchone() != ('ok',):
            raise ValueError('Database check failed.')
    finally:
        db.close()


def install(folder, source=None, version='6.5'):
    target = folder / filename(version)
    if target.exists():
        raise FileExistsError(f'{target.name} already exists. Open it from the library.')
    if shutil.disk_usage(folder).free < 2_000_000_000:
        raise OSError('Please free at least 2 GB for setup.')
    with TemporaryDirectory(dir=folder, prefix='manual-setup-') as tmp:
        tmp = Path(tmp)
        downloaded = source is None
        if downloaded:
            source = tmp / ARCHIVE
            download(source, version)
        print('Verifying the original ZIP...', flush=True)
        digest = verify(source, version, downloaded)
        output = tmp / target.name
        with ZipFile(source) as archive:
            pack.index(archive, output, version)
        print('Optimizing images...', flush=True)
        compact.compact(output)
        print('Checking the library...', flush=True)
        validate(output, version, digest)
        print('Installing library...', flush=True)  # Last cancellation point before commit.
        # Same-volume rename on Windows refuses to replace an existing library.
        output.rename(target)


class Progress:
    """Report whole lines to the native UI; cancellation unwinds temporary files."""
    def __init__(self, stream, cancel):
        self.stream, self.cancel = stream, cancel

    def check_cancelled(self):
        if self.cancel.exists():
            raise InterruptedError('Import cancelled.')

    def write(self, text):
        self.check_cancelled()
        return self.stream.write(text)

    def flush(self):
        self.stream.flush()


def main():
    frozen = getattr(sys, 'frozen', False)
    folder = Path(sys.executable).resolve().parent if frozen else Path(__file__).resolve().parents[1] / 'dist'
    if frozen and '--job' not in sys.argv[1:]:
        reader = folder / 'Unity Manual.exe'
        if not reader.is_file():
            import ctypes
            ctypes.windll.user32.MessageBoxW(None, 'Extract the entire ZIP. Keep Unity Manual.exe beside Import Manual.exe.', 'Unity Manual', 16)
            return 1
        args = [str(Path(a).resolve()) if a.lower().endswith('.zip') else a for a in sys.argv[1:]]
        subprocess.Popen([str(reader), '--import', *args], cwd=folder,
                         env=dict(__import__('os').environ, PYINSTALLER_RESET_ENVIRONMENT='1'))
        return 0
    args = argparse.ArgumentParser(description='Build an English offline library beside the reader.')
    args.add_argument('archive', nargs='?', type=Path)
    args.add_argument('--version', choices=VERSIONS, default='6.5')
    args.add_argument('--job', type=int)
    args.add_argument('--download', action='store_true')
    args.add_argument('--yes', action='store_true')
    opt = args.parse_args()
    folder.mkdir(parents=True, exist_ok=True)
    log = None
    original = sys.stdout
    if opt.job is not None:
        path = folder / f'.import-{opt.job}.log'
        log = path.open('x', encoding='utf-8', buffering=1)
        sys.stdout = Progress(log, path.with_suffix('.cancel'))
    try:
        if opt.archive and opt.download:
            raise ValueError('Choose a ZIP or a download, not both.')
        source = None if opt.download else local_source(folder, opt.archive)
        if source is None and not (opt.download or opt.yes):
            raise ValueError('Select a ZIP or confirm the Unity download.')
        install(folder, source, opt.version)
        print('Ready.', file=log or sys.stdout, flush=True)
        return 0
    except (Exception, KeyboardInterrupt) as error:
        if isinstance(error, (BadZipFile, KeyError)):
            error = 'Invalid documentation ZIP. Use the English archive from Unity.'
        reason = ' '.join(str(error).splitlines()) or 'Import interrupted.'
        print(f'Error: {reason}', file=log or sys.stderr, flush=True)
        return 1
    finally:
        sys.stdout = original
        if log:
            log.close()


if __name__ == '__main__':
    sys.exit(main())
