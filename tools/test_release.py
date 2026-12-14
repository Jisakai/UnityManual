"""Check the actual Windows artifacts before publishing a release."""
from pathlib import Path
from zipfile import ZipFile
import hashlib
import unittest

ROOT = Path(__file__).resolve().parents[1]
PREFIX = 'Unity Manual/'
PUBLIC = ROOT / 'target/releases/Unity-Manual-Windows-x64.zip'
PERSONAL = ROOT / 'Unity-Manual-6.5-Offline-Windows-x64.zip'
READER = ROOT / 'target/public/release/unity-manual.exe'


def checksum(stream):
    digest = hashlib.sha256()
    while chunk := stream.read(1024 * 1024):
        digest.update(chunk)
    return digest.digest()


class ReleaseTests(unittest.TestCase):
    def check_archive(self, path, files, extra_notices):
        files = {'Unity Manual.exe': READER, 'README.md': ROOT / 'README.md',
                 'LICENSE': ROOT / 'LICENSE',
                 'Fastframe-LICENSE.txt': ROOT / 'licenses/Fastframe-LICENSE.txt',
                 'Inter-LICENSE.txt': ROOT / 'licenses/Inter-LICENSE.txt', **files}
        names = [*files, 'Reader-Notices.txt', *extra_notices]
        self.assertTrue(path.is_file(), f'Missing archive: {path}')
        with ZipFile(path) as z:
            self.assertCountEqual(z.namelist(), [PREFIX + n for n in names])
            for name, src in files.items():
                with z.open(PREFIX + name) as archived, src.open('rb') as built:
                    self.assertEqual(checksum(archived), checksum(built), name)
            self.assertIn(b'fastframe-ui', z.read(PREFIX + 'Reader-Notices.txt'))
            if extra_notices:
                self.assertIn(b'lxml', z.read(PREFIX + 'Importer-Notices.txt'))

    def test_public_is_reader_and_importer_only(self):
        self.check_archive(PUBLIC, {'Import Manual.exe': ROOT / 'target/release-tools/Import Manual.exe'},
                           ['Importer-Notices.txt'])

    def test_personal_includes_local_index(self):
        self.check_archive(PERSONAL, {'Manual-6.5.db': ROOT / 'dist/Manual-6.5.db',
                                      'Import Manual.exe': ROOT / 'target/release-tools/Import Manual.exe'}, ['Importer-Notices.txt'])


if __name__ == '__main__':
    unittest.main()
