"""Draws the wear texture of the neon kit and the ground: seamless noise, one use a channel (R broad grime, G streaks and
scratches, B grain). Needs numpy, so run it with Blender's Python:

    blender -b --python tools/art/make_detail.py
"""

from pathlib import Path

import bpy
import numpy as np

OUT = Path(__file__).resolve().parents[2] / "client" / "models" / "neon" / "materials" / "detail.png"
N = 512
rng = np.random.default_rng(11)


def noise(slope, stretch=(1, 1), seed_rng=rng):
    """Seamless noise with a power-law spectrum, stretched, evened out to 0..1."""
    fy, fx = np.meshgrid(np.fft.fftfreq(N) * stretch[1], np.fft.fftfreq(N) * stretch[0], indexing="ij")
    f = np.hypot(fx, fy)
    f[0, 0] = 1
    spectrum = np.fft.fft2(seed_rng.normal(size=(N, N))) / f ** slope
    spectrum[0, 0] = 0
    field = np.real(np.fft.ifft2(spectrum))
    return np.argsort(np.argsort(field.ravel())).reshape(N, N) / (N * N - 1)


grime = 0.7 * noise(1.7) + 0.3 * noise(1.0)
streaks = 0.75 * noise(1.1, (1, 9)) + 0.25 * noise(0.9)
grain = 0.5 * noise(0.5) + 0.5 * noise(1.1)
pixels = np.ones((N, N, 4), np.float32)
for i, channel in enumerate((grime, streaks, grain)):
    channel = (channel - channel.min()) / (channel.max() - channel.min())
    pixels[..., i] = channel
image = bpy.data.images.new("detail", N, N)
image.colorspace_settings.name = "Non-Color"
image.pixels.foreach_set(pixels.ravel())
image.filepath_raw = str(OUT)
image.file_format = "PNG"
image.save()
print("DETAIL_OK", OUT)
