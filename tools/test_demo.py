"""Check the exported README demo, not the encoder settings. Run after record_demo.py."""
import json
import subprocess
import unittest
from pathlib import Path

import numpy as np
from PIL import Image, ImageSequence

ROOT = Path(__file__).resolve().parents[1]
GIF = ROOT / 'assets/demo.gif'
MP4 = ROOT / 'assets/demo.mp4'


class DemoTests(unittest.TestCase):
    def test_search_gradients(self):
        # Frame 51 is the search still, before the Enter cue. Average small
        # patches so spatial dithering is allowed but broad contour bands fail.
        with Image.open(GIF) as gif, Image.open(ROOT / 'docs/search.png') as still:
            gif.seek(51)
            frame = gif.convert('RGB')
            for box in ((620, 270, 1180, 730), (8, 300, 23, 715)):
                with self.subTest(box=box):
                    actual = np.asarray(frame.crop(box).reduce(8), dtype=np.int16)
                    expected = np.asarray(still.convert('RGB').crop(box).reduce(8))
                    self.assertLess(np.abs(actual - expected).mean(), 1.5)

    def test_window_and_motion(self):
        self.assertTrue(GIF.is_file(), 'Missing assets/demo.gif')
        with Image.open(GIF) as gif:
            self.assertEqual(gif.info['loop'], 0)
            self.assertEqual(gif.size, (1300, 840))
            frames = []
            for frame in ImageSequence.Iterator(gif):
                self.assertEqual(frame.info['duration'], 50)
                frames.append(np.asarray(frame.convert('RGB').resize((260, 168))))
        rgb = np.stack(frames).astype(np.int16)
        self.assertEqual(len(rgb), 156)
        # The entire toolbar and pane edges should survive the loop. The colors
        # behind the sidebar should move even while the reader itself is still.
        self.assertLess(np.abs(rgb[-1] - rgb[0]).mean(), 1.0)
        self.assertGreater(np.ptp(rgb[:, 35:95, :2], axis=0).mean(), 4)
        self.assertGreater(np.abs(np.diff(rgb, axis=0)).mean(axis=(1, 2, 3)).max(), 4)
        self.assertTrue(MP4.is_file(), 'Missing assets/demo.mp4')
        probe = subprocess.check_output(['ffprobe', '-v', 'error', '-show_streams',
                                         '-of', 'json', MP4])
        video, = json.loads(probe)['streams']
        self.assertEqual(video['codec_name'], 'h264')
        self.assertEqual(video['pix_fmt'], 'yuv420p')
        self.assertEqual((video['width'], video['height']), (1300, 840))
        self.assertAlmostEqual(float(video['duration']), len(rgb) / 20, places=2)
        pixels = subprocess.check_output(['ffmpeg', '-v', 'error', '-i', MP4, '-vf',
                                          'scale=260:168', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-'])
        mp4 = np.frombuffer(pixels, dtype=np.uint8).reshape(rgb.shape)
        self.assertLess(np.abs(mp4 - rgb).mean(axis=(1, 2, 3)).max(), 8)
        for name in ('article', 'search'):
            with Image.open(ROOT / f'docs/{name}.png') as still:
                self.assertEqual(still.size, (1300, 840))
                ref = np.asarray(still.convert('RGB').resize((260, 168)))
                self.assertLess(np.abs(rgb - ref).mean(axis=(1, 2, 3)).min(), 4)


if __name__ == '__main__':
    unittest.main()
