"""Guard the actual on-disk media consumed by the low-memory reader."""
import io, sqlite3, sys
from pathlib import Path
from PIL import Image
root = Path(__file__).resolve().parents[1]
with Image.open(root/'assets/folio.jpg') as im:
    assert im.width <= 1440, 'Oversized home banner'
con = sqlite3.connect(Path(sys.argv[1]).resolve().as_uri()+'?mode=ro',uri=True)
images=0
for path, blob in con.execute('SELECT path,data FROM media'):
    with Image.open(io.BytesIO(blob)) as im:
        assert im.format in ('JPEG','PNG','WEBP','GIF'), (path, im.format)
        assert max(im.size)<=2048 and im.width*im.height<=2500000, (path, im.size)
        assert len(blob) < 4*1024*1024, (path,len(blob))
        images+=1
print(f'{images} runtime images within budget')
