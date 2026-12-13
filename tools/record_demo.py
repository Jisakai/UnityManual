"""Record the Windows reader at 100% display scale. Requires Pillow, NumPy, SciPy and FFmpeg."""
from bisect import bisect_right
from math import cos, sin, tau
import os
from pathlib import Path
import shutil
import subprocess as sp
import tempfile

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFont
from scipy.spatial import cKDTree

ROOT = Path(__file__).resolve().parents[1]
SIZE = (1300, 840)
FPS, COUNT = 20, 156
LETTERS = (23, 26, 28, 31, 34, 37, 39, 41, 44)
STILLS = {'search': (51, '--search=Rigidbody'), 'article': (78, 'ScriptReference/Rigidbody')}


def capture(work):
    # Use the shipping binary's preview path for clean stills. The opt-in build
    # also exercises the real search shortcuts, worker and scroll area in order.
    exe = ROOT / 'dist/Unity Manual.exe'
    if not exe.is_file() or not exe.with_name('Manual-6.5.db').is_file():
        raise FileNotFoundError('Place Unity Manual.exe and Manual-6.5.db in dist/')
    env = dict(os.environ, LOCALAPPDATA=str(work / 'profile'))
    start = sp.STARTUPINFO()
    start.dwFlags = sp.STARTF_USESHOWWINDOW
    start.wShowWindow = 4  # SW_SHOWNOACTIVATE
    for name, (_, target) in STILLS.items():
        png = work / f'{name}-raw.png'
        sp.run([exe, '--version=6.5', target], cwd=ROOT, check=True, timeout=30,
               startupinfo=start, env=dict(env, UNITY_READER_PREVIEW=str(png)))
        with Image.open(png) as image:
            if image.size != SIZE or image.mode != 'RGBA' or image.getchannel('A').getextrema()[0] == 255:
                raise ValueError('Expected a transparent 1300x840 preview at 100% scaling')
            image.load()
    sp.run(['cargo', 'build', '--locked', '--features', 'record-demo', '--target-dir', 'target'],
           cwd=ROOT, check=True)
    sp.run([ROOT / 'target/debug/unity-manual.exe'], cwd=ROOT, check=True, timeout=90,
           startupinfo=start, env=dict(env, UNITY_READER_DEMO=str(work / 'raw')))


def backdrop(n):
    # Periodic orbits with different phases; bend their edges together, with
    # a quiet center for small type. Work at low resolution before upsampling.
    t = tau * n / COUNT
    y, x = np.mgrid[0:1:105j, 0:1:163j]
    u = x + .055 * np.sin(6*y - t) + .024 * np.cos(9*x + 5*y + t)
    v = y + .085 * np.cos(5*x + t) + .028 * np.sin(10*y - 2*t)
    blobs = [
        (.09 + .12*cos(t), .25 + .22*sin(t), .24, .31, (33, 53, 150)),
        (.11 - .10*sin(t), .81 + .18*cos(t), .23, .32, (0, 84, 86)),
        (.83 + .13*sin(t), .19 - .19*cos(t), .26, .33, (101, 30, 128)),
        (.94 - .12*cos(t), .79 - .29*sin(t), .22, .29, (122, 30, 57)),
        (.53 + .20*cos(t), .99 + .09*sin(2*t), .30, .23, (24, 35, 100)),
    ]
    rgb = np.full((*x.shape, 3), (10, 14, 23), dtype=float)
    for cx, cy, rx, ry, color in blobs:
        power = ((u-cx)/rx)**2 + ((v-cy)/ry)**2
        rgb += np.exp(-power)[..., None] * color
    return Image.fromarray(np.clip(rgb, 0, 255).astype('uint8')).resize(SIZE, Image.Resampling.BICUBIC)


def composite(capture, background):
    # egui writes premultiplied RGB, even in its PNG previews. Applying alpha
    # to those channels again would darken both the panes and the glyph edges.
    clear = ImageChops.invert(capture.getchannel('A')).convert('RGB')
    return ImageChops.add(capture.convert('RGB'), ImageChops.multiply(background, clear))


def pose(n):
    if n < 15 or n >= 151:
        return 'home'
    if n < LETTERS[0]:
        return 'focus'
    if n < 68:
        return f'type-{bisect_right(LETTERS, n)}'
    return f'scroll-{min(26, max(0, n-100))}'


def cue(frame, xy, keys, intensity):
    # Put shortcut cues in empty space next to the relevant control.
    label = Image.new('RGBA', (260, 96))
    draw = ImageDraw.Draw(label)
    font = ImageFont.truetype('seguisb.ttf', 45)
    x = 2
    for key in keys:
        w = round(draw.textlength(key, font=font)) + 51
        draw.rounded_rectangle((x, 4, x+w, 90), 17, '#192633', '#73bfff', 3)
        draw.text((x+w/2, 45), key, '#edf6ff', font, anchor='mm')
        x += w + 14
    label = label.resize((76, 28), Image.Resampling.LANCZOS)
    frame.paste(label, xy, label.getchannel('A').point(lambda a: a * intensity))


def color_pairs(colors, palette):
    # Mix two nearby shades to approximate each source color. Penalize long
    # jumps so the dither doesn't introduce bright specks on dark backgrounds.
    _, ids = cKDTree(palette).query(colors, k=10)
    first = palette[ids[:, :1]]
    delta = palette[ids[:, 1:]] - first
    length2 = np.maximum((delta * delta).sum(axis=2), 1)
    projection = ((colors[:, None] - first) * delta).sum(axis=2) / length2
    weight = np.clip((projection - .04) / .92, 0, .5)
    benefit = length2 * weight ** 2
    row = np.arange(len(colors))
    best = benefit.argmax(axis=1)
    return ids[:, 0], ids[row, best + 1], np.rint(16 * weight[row, best])


def gif_frames(work, ffmpeg):
    # Use a stable palette within each shot. Reuse the home palette across
    # the loop seam. Index 255 means keep the previous pixel, never a near match.
    raw = np.memmap(work / 'frames.rgb', np.uint8, 'r', shape=(COUNT, SIZE[1], SIZE[0], 3))
    order = np.tile([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]],
                    (SIZE[1] // 4, SIZE[0] // 4))
    shots = ((0, LETTERS[0]), (LETTERS[0], 68), (68, 112), (112, 151), (151, COUNT))
    for start, stop in shots:
        path = work / f'palette-{start if start != 151 else 0}.png'
        if start != 151:
            sp.run([*ffmpeg[:-1], '-ss', str(start / FPS), '-t', str((stop-start) / FPS),
                    '-i', 'frames.rgb', '-vf', 'palettegen=max_colors=256:reserve_transparent=1',
                    '-frames:v', '1', '-update', '1', path], cwd=work, check=True)
        with Image.open(path) as image:
            palette = np.asarray(image.convert('RGB')).reshape(256, 3)
        # Cache the pair for each distinct RGB value instead of searching per pixel.
        lookup = np.zeros((1 << 24, 3), dtype=np.uint8)
        previous = None
        for frame in raw[start:stop]:
            key = (frame[..., 0].astype(np.uint32) * 256 + frame[..., 1]) * 256 + frame[..., 2]
            keys = np.unique(key[lookup[key, 2] == 0])
            if keys.size:
                colors = ((keys[:, None] >> [16, 8, 0]) & 255).astype(np.float32)
                a, b, count = color_pairs(colors, palette[:255].astype(np.float32))
                # Zero is the uncached sentinel. Leave bright type and edges undithered.
                count[colors[:, 1] >= 85] = 0
                lookup[keys] = np.column_stack((a, b, count + 1))
            gray = np.asarray(Image.fromarray(frame).convert('L'), dtype=np.int16)
            smooth = np.abs(np.diff(gray, axis=1, prepend=gray[:, :1])) <= 2
            smooth &= np.abs(np.diff(gray, axis=0, prepend=gray[:1])) <= 2
            blend = smooth & (order + 1 < lookup[key, 2])
            pixels = np.where(blend, lookup[key, 1], lookup[key, 0])
            delta = pixels if previous is None else np.where(pixels == previous, 255, pixels)
            previous = pixels
            indexed = Image.fromarray(delta.astype(np.uint8, copy=False))
            indexed.putpalette(palette.tobytes())
            yield indexed


def render(work):
    last, image = None, None
    with (work / 'frames.rgb').open('wb') as stream:
        for n in range(COUNT):
            name = pose(n)
            if image is None or name != last:
                data = (work / f'raw/{name}.rgba').read_bytes()
                image = Image.frombytes('RGBA', SIZE, data)
                last = name
            bg = backdrop(n)
            frame = composite(image, bg)
            if 10 <= n < 26:
                cue(frame, (429, 17), ('Ctrl', 'K'), min(1, (n-9)/4, (26-n)/4))
            if 55 <= n < 68:
                strength = min(1, (n-54)/4)
                draw = ImageDraw.Draw(frame, 'RGBA')
                draw.rounded_rectangle((290, 206, 1269, 259), 9, (100, 177, 241, int(strength*28)))
                cue(frame, (421, 219), ('Enter',), strength)
            for still, (index, _) in STILLS.items():
                if n == index:
                    with Image.open(work / f'{still}-raw.png') as preview:
                        composite(preview, bg).save(work / f'{still}.png')
            stream.write(frame.tobytes())


def encode(work):
    ffmpeg = ['ffmpeg', '-hide_banner', '-loglevel', 'error', '-y', '-f', 'rawvideo',
              '-pix_fmt', 'rgb24', '-video_size', '1300x840', '-framerate', str(FPS), '-i']
    sp.run([*ffmpeg, 'frames.rgb', '-c:v', 'libx264', '-preset', 'medium', '-crf', '15', '-pix_fmt', 'yuv420p',
            '-movflags', '+faststart', 'demo.mp4'], cwd=work, check=True)
    frames = gif_frames(work, ffmpeg)
    next(frames).save(work / 'demo.gif', save_all=True, append_images=frames, loop=0,
                      transparency=255, disposal=1, duration=1000 // FPS, optimize=False)


def main():
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as folder:
        work = Path(folder).resolve()
        capture(work)
        render(work)
        encode(work)
        for name in ('demo.mp4', 'demo.gif', 'search.png', 'article.png'):
            dest = ROOT / ('docs' if name.endswith('.png') else 'assets') / name
            shutil.copyfile(work / name, dest)
            print(dest.relative_to(ROOT), dest.stat().st_size, 'bytes')


if __name__ == '__main__':
    main()
