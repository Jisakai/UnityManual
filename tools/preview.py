"""Exercise the real native window without a browser or foreground keyboard input."""
from pathlib import Path
import os, subprocess, sys
from PIL import Image,ImageStat
exe=Path(sys.argv[1]).resolve()
out=Path(sys.argv[2]).resolve()
out.mkdir(parents=True,exist_ok=True)
cases={'home':'Manual/UnityManual','article':'Manual/class-Rigidbody','code':'ScriptReference/MonoBehaviour.Update','search':'--search=Rigidbody','settings':'--settings'}
for name in sys.argv[3:] or cases:
    dest=out/(name+'.png')
    dest.unlink(missing_ok=True)
    proc=subprocess.run([str(exe),cases[name]],env=dict(os.environ,UNITY_READER_PREVIEW=str(dest)),timeout=24)
    if proc.returncode:raise RuntimeError(f'{name} exited with {proc.returncode:#x}')
    with Image.open(dest) as im:
        print(name,im.size,'RGB deviations',ImageStat.Stat(im.convert('RGB')).stddev,flush=True)
        assert im.width>=710 and im.height>=460 and max(ImageStat.Stat(im.convert('RGB')).stddev)>8
