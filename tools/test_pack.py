import json
import sqlite3
import sys
import zlib
from pathlib import Path

# Run against the real offline archive build, not an online fallback or fixtures.
path = Path(sys.argv[1])
assert path.is_file(), 'Missing offline library'
db = sqlite3.connect(path.resolve().as_uri()+'?mode=ro', uri=True)
assert db.execute('pragma quick_check').fetchone() == ('ok',)
edition = db.execute('pragma user_version').fetchone()[0]
chapters, inspector = {
    65: (37, 'ScriptInInspector.png'),
    67: (39, 'script-in-inspector.png'),
}[edition]
assert db.execute("select count(*) from pages where path like 'Manual/%'").fetchone()[0] >= 3550
assert db.execute('select count(*) from toc where depth=0').fetchone()[0] == chapters
assert not db.execute('select path from toc except select path from pages').fetchall()
if edition == 67:
    assert db.execute("select 1 from toc where path='Manual/WhatsNewUnity67'").fetchone()

def body(key):
    data = db.execute('select body from pages where path=?',(key,)).fetchone()[0]
    return json.loads(zlib.decompress(data))

mono=body('Manual/class-MonoBehaviour')
assert any(b['kind']=='code' and 'void Start()' in b['text'] for b in mono)
assert 'ScriptReference/MonoBehaviour.Update' in json.dumps(mono)
assert any(b['kind']=='image' and b['src'].endswith(inspector) for b in mono)
assert 'Leave feedback' not in json.dumps(mono)
assert any(b['kind']=='table' and 'Mass' in json.dumps(b) for b in body('Manual/class-Rigidbody'))
assert 'Update' in json.dumps(body('ScriptReference/MonoBehaviour.Update'))
assert db.execute("select count(*) from search where search match 'Rigidbody AND mass'").fetchone()[0] > 0
assert db.execute("select count(*) from media").fetchone()[0] > 1800
for diagram in ('animation-update-sequence','monobehaviour_flowchart'):
    w,h,sig=db.execute('select w,h,substr(data,1,8) from media where path=?',('uploads/Main/'+diagram+'.svg',)).fetchone()
    assert w==1800 and h>w and sig==b'\x89PNG\r\n\x1a\n'
print('Offline content, links, code, tables, images, TOC, FTS and integrity OK')
