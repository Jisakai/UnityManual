"""Produce a bounded-memory reader pack. Run after pack.py. Keeps natural layout dimensions."""
from pathlib import Path
from contextlib import closing
import io, sqlite3, sys, json, zlib, math, shutil
from PIL import Image

def compact(src):
    dest=src.with_suffix('.compact')
    if dest.exists(): raise RuntimeError('Remove the old temporary .compact file first')
    shutil.copyfile(src,dest)
    with closing(sqlite3.connect(dest)) as db:
        count = optimize(db)
    print('Media optimized:',count,'bytes',src.stat().st_size,'->',dest.stat().st_size)
    dest.replace(src)

def optimize(db):
    db.execute('pragma journal_mode=off')
    db.execute('pragma synchronous=off')
    home=json.loads(zlib.decompress(db.execute("select body from pages where path='Manual/UnityManual'").fetchone()[0]))
    cards={b['src'] for b in home if b['kind']=='feature'}
    count=0
    media = db.execute('select path,w,h from media').fetchall()
    for seq, (key,w,h) in enumerate(media):
        if seq % 50 == 0: print(f'Optimize {seq} {len(media)}', flush=True)
        blob=db.execute('select data from media where path=?',(key,)).fetchone()[0]
        with Image.open(io.BytesIO(blob)) as image:
            # Rust displays a still for GIFs. Store just that frame, not the entire animation.
            photo=image.format in ('JPEG','AVIF')
            cap=512 if key in cards else (1800 if photo else 2048)
            scale=min(1,cap/max(w,h),math.sqrt(2450000/(w*h)))
            if image.format not in ('AVIF','GIF') and scale>=1 and len(blob)<3900000:continue
            dst=(max(1,int(w*scale)),max(1,int(h*scale)))
            img=image.convert('RGB' if photo else 'RGBA')
            if img.size!=dst:img=img.resize(dst,Image.Resampling.LANCZOS)
            out=io.BytesIO()
            if photo:img.save(out,'JPEG',quality=93,subsampling=0)
            else:img.save(out,'PNG',compress_level=4)
            if out.tell()>3900000:
                out=io.BytesIO();img.save(out,'WEBP',quality=94,method=4)
            db.execute('UPDATE media SET data=? WHERE path=?',(out.getvalue(),key));count+=1
    db.execute('create index if not exists lookup_case on pages(path collate nocase)')
    db.commit();db.execute('vacuum');assert db.execute('pragma integrity_check').fetchone()==('ok',)
    return count
if __name__=='__main__':compact(Path(sys.argv[1]))
