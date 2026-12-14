"""Offline tests for the release importer. No downloads."""
from pathlib import Path
from contextlib import redirect_stdout
import io, tempfile, unittest, zipfile
import pack

class ImportTests(unittest.TestCase):
    def test_packer_cli_protects_versioned_libraries(self):
        import sqlite3, subprocess, sys
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            archive = folder / 'source.zip'
            with zipfile.ZipFile(archive, 'w') as z:
                z.writestr(pack.ROOT + 'Manual/docdata/toc.json',
                           '{"children":[{"title":"Unity 6.3", "link":"UnityManual"}]}')

            def build(target):
                return subprocess.run([sys.executable, pack.__file__, archive, target],
                                      cwd=folder, capture_output=True, timeout=20)

            wrong = folder / 'Manual-6.5.db'
            wrong.write_bytes(b'preserve this edition')
            result = build(wrong)
            self.assertEqual(wrong.read_bytes(), b'preserve this edition')
            self.assertNotEqual(result.returncode, 0)
            mismatch = folder / 'manual-6.0.DB'
            self.assertNotEqual(build(mismatch).returncode, 0)
            self.assertFalse(mismatch.exists())
            correct = folder / 'Manual-6.3.db'
            result = build(correct)
            self.assertEqual(result.returncode, 0, result.stderr)
            db = sqlite3.connect(correct)
            try:
                self.assertEqual(db.execute('PRAGMA user_version').fetchone(), (63,))
            finally:
                db.close()
            self.assertNotEqual(build(correct).returncode, 0)
            self.assertFalse(list(folder.glob('*.building')))

    def test_cancel_mid_percent_stops_before_next_read(self):
        import import_manual as setup
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            cancel = folder / 'cancel'

            class SlowDownload:
                url = setup.url('6.5')
                status = 200
                headers = {'Content-Length': '500000000'}
                reads = 0

                def __enter__(self):
                    return self

                def __exit__(self, *args):
                    pass

                def read(self, amount):
                    self.reads += 1
                    if self.reads == 2:
                        cancel.touch()
                    if self.reads > 2:
                        raise AssertionError('Worker read another chunk after cancellation')
                    return b'x' * min(amount, 65536)

                read1 = read

            response = SlowDownload()
            log = io.StringIO()
            with patch.object(setup, 'urlopen', return_value=response), \
                 redirect_stdout(setup.Progress(log, cancel)):
                with self.assertRaises(InterruptedError):
                    setup.install(folder, version='6.5')
            self.assertEqual(response.reads, 2)
            self.assertEqual(log.getvalue().count('Download '), 1)
            self.assertEqual(list(folder.iterdir()), [cancel])

    def test_final_cancel_preserves_other_editions(self):
        import import_manual as setup
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as tmp:
            folder=Path(tmp)
            cancel=folder/'stop'
            original=folder/'Manual-6.0.db'
            original.write_bytes(b'original')
            def index(z, output, version): output.write_bytes(b'db')
            def validate(*args): cancel.touch()
            with zipfile.ZipFile(folder/'stub.zip', 'w'): pass
            with patch.object(setup, 'verify', return_value='hash'), patch.object(pack,'index',index), \
                 patch.object(setup.compact, 'compact',lambda p: None), patch.object(setup, 'validate',validate), \
                 redirect_stdout(setup.Progress(io.StringIO(),cancel)):
                with self.assertRaises(InterruptedError): setup.install(folder, folder/'stub.zip','6.3')
            self.assertFalse((folder/'Manual-6.3.db').exists())
            self.assertEqual(original.read_bytes(), b'original')

    def test_legacy_heading_uses_its_own_toc_children(self):
        import sqlite3, json, zlib
        with tempfile.TemporaryDirectory() as folder, zipfile.ZipFile(io.BytesIO(), 'w') as z:
            toc = [{'title':'Unity User Manual 2022.3 (LTS)', 'link':'UnityManual'},
                   {'title':'Audio Reference', 'link':'null', 'children':[
                       {'title':'Audio Clip', 'link':'class-AudioClip'}]}]
            z.writestr(pack.ROOT+'Manual/docdata/toc.json', json.dumps({'children':toc}))
            z.writestr(pack.ROOT+'Manual/AudioReference.html',
                       '<div id="_leavefeedback"></div><h1>Audio Reference</h1><div class="clear"></div><div id="_content"></div>')
            output = Path(folder) / 'Manual-2022.3.db'
            pack.index(z, output, '2022.3')
            con = sqlite3.connect(output)
            try:
                self.assertEqual(con.execute('SELECT path FROM toc WHERE depth=0 ORDER BY rowid DESC LIMIT 1').fetchone(), ('Manual/AudioReference',))
                blocks = json.loads(zlib.decompress(con.execute('SELECT body FROM pages').fetchone()[0]))
                self.assertEqual(blocks[0]['runs'][0], ['Audio Clip', 0, 'Manual/class-AudioClip'])
            finally:
                con.close()

    def test_cancellation_does_not_lock_partial_index(self):
        import import_manual as setup
        with tempfile.TemporaryDirectory() as folder, zipfile.ZipFile(io.BytesIO(), 'w') as z:
            z.writestr(pack.ROOT+'Manual/docdata/toc.json','{"children":[{"title":"Unity 6.5", "link":"UnityManual"}]}')
            z.writestr(pack.ROOT+'Manual/UnityManual.html', 'dummy')
            output = Path(folder) / 'Manual-6.5.db'
            with redirect_stdout(setup.Progress(io.StringIO(), Path(folder))):
                try:
                    pack.index(z, output)
                except InterruptedError:
                    output.with_suffix('.building').unlink(missing_ok=True)
                else:
                    self.fail('Cancellation ignored')

    def test_version_specific_installer(self):
        import import_manual as setup
        self.assertIn('6.7', setup.VERSIONS)
        self.assertEqual(setup.filename('6.7'), 'Manual-6.7.db')
        self.assertEqual(setup.url('6.7'),
                         'https://cloudmedia-docs.unity3d.com/docscloudstorage/en/6000.7/UnityDocumentation.zip')
        self.assertRegex(setup.SNAPSHOTS['6.7'], r'^[0-9a-f]{64}$')
        self.assertEqual(setup.filename('6.0'), 'Manual-6.0.db')
        self.assertIn('/en/6000.3/', setup.url('6.3'))
        with self.assertRaises(ValueError): setup.filename('../6.5')
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder)
            existing = base / 'Manual-6.5.db'
            existing.write_bytes(b'existing')
            source = base / 'UnityDocumentation.zip'
            source.write_bytes(b'bad')
            with self.assertRaises(ValueError): setup.install(base,source,'6.3')
            self.assertEqual(existing.read_bytes(), b'existing')
            self.assertFalse((base / 'Manual-6.3.db').exists())
            self.assertFalse(list(base.glob('manual-setup-*')))

    def test_indexing_does_not_announce_installation(self):
        progress = io.StringIO()
        with tempfile.TemporaryDirectory() as folder, zipfile.ZipFile(io.BytesIO(), 'w') as z:
            z.writestr(pack.ROOT + 'Manual/docdata/toc.json',
                       '{"children":[{"title":"Unity 6.5","link":"UnityManual"}]}')
            output = Path(folder) / 'Manual-6.5.db'
            with redirect_stdout(progress):
                pack.index(z, output)
            self.assertTrue(output.is_file())
            self.assertNotIn('Ready', progress.getvalue())

    def test_other_version_is_not_silently_indexed_as_65(self):
        import sqlite3
        with tempfile.TemporaryDirectory() as folder, zipfile.ZipFile(io.BytesIO(), 'w') as z:
            z.writestr(pack.ROOT + 'Manual/docdata/toc.json',
                       '{"children":[{"title":"Unity 6.3 User Manual","link":"UnityManual"}]}')
            output = Path(folder) / 'Manual-6.3.db'
            pack.index(z, output, '6.3')
            con = sqlite3.connect(output)
            try:
                self.assertEqual(con.execute('PRAGMA user_version').fetchone(), (63,))
            finally:
                con.close()
            with self.assertRaisesRegex(ValueError, '6.5'):
                pack.index(z, Path(folder) / 'wrong.db', '6.5')

    def test_profiler_fallback(self):
        key='uploads/Main/profiler-module-editor-user-counters.png'
        for png in (None, b'', b'png'):
            with self.subTest(png=png), zipfile.ZipFile(io.BytesIO(),'w') as z:
                if png is not None: z.writestr(pack.ROOT+key, png)
                z.writestr(pack.ROOT+key[:-3]+'jpg',b'jpeg')
                files={n[len(pack.ROOT):].lower():n[len(pack.ROOT):] for n in z.namelist()}
                self.assertEqual(pack.image_source(z,files,key), png or b'jpeg')

    def test_reject_damaged_archive_before_replacing(self):
        import import_manual as setup
        with tempfile.TemporaryDirectory() as folder:
            folder=Path(folder)
            src=folder/'UnityDocumentation.zip'
            src.write_bytes(b'incomplete')
            with self.assertRaises(ValueError): setup.verify(src)
            dst=folder/setup.PACK
            dst.write_bytes(b'existing')
            with self.assertRaises(FileExistsError): setup.install(folder,src)
            self.assertEqual(dst.read_bytes(),b'existing')

    def test_offline_source(self):
        import import_manual as setup
        with tempfile.TemporaryDirectory() as folder:
            folder=Path(folder)
            self.assertIsNone(setup.local_source(folder, None))
            local=folder/'UnityDocumentation.zip'
            local.touch()
            self.assertEqual(setup.local_source(folder,None),local)
            self.assertEqual(setup.local_source(folder,local),local)

if __name__=='__main__':unittest.main()
