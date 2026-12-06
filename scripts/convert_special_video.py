#!/usr/bin/env python3
"""Convert Gemini-generated special-move MP4s to transparent animated WebP.
This script only converts Gemini video output; it never creates substitute artwork.
"""
from __future__ import annotations
import argparse
import json
import subprocess
from pathlib import Path

import imageio_ffmpeg
import numpy as np
from PIL import Image
from scipy import ndimage

FPS = 15
WINDOW_FRAMES = 24
WORK_SIZE = 320


def read_video(path: Path) -> np.ndarray:
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    vf = f"fps={FPS},scale={WORK_SIZE}:{WORK_SIZE}:force_original_aspect_ratio=decrease,pad={WORK_SIZE}:{WORK_SIZE}:(ow-iw)/2:(oh-ih)/2:color=0x00FF00"
    command = [ffmpeg, "-v", "error", "-i", str(path), "-vf", vf, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]
    raw = subprocess.check_output(command)
    frame_bytes = WORK_SIZE * WORK_SIZE * 3
    if len(raw) % frame_bytes:
        raise RuntimeError("Unexpected raw frame size")
    return np.frombuffer(raw, dtype=np.uint8).reshape((-1, WORK_SIZE, WORK_SIZE, 3)).copy()


def background_color(frames: np.ndarray) -> np.ndarray:
    patches = np.concatenate([
        frames[:, :16, :16].reshape(-1, 3),
        frames[:, :16, -16:].reshape(-1, 3),
        frames[:, -16:, :16].reshape(-1, 3),
        frames[:, -16:, -16:].reshape(-1, 3),
    ])
    return np.median(patches.astype(np.float32), axis=0)


def color_distance(frames: np.ndarray, bg: np.ndarray) -> np.ndarray:
    # Chroma-heavy distance is robust to illumination and MP4 noise.
    f = frames.astype(np.float32)
    delta = f - bg.reshape(1, 1, 1, 3)
    chroma = delta[..., 1] - (delta[..., 0] + delta[..., 2]) * 0.5
    luma = delta.mean(axis=-1) * 0.30
    return np.sqrt(chroma * chroma + luma * luma + (delta * delta).sum(axis=-1) * 0.18)


def alpha_matte(frames: np.ndarray, bg: np.ndarray) -> np.ndarray:
    distance = color_distance(frames, bg)
    soft = np.clip((distance - 20.0) / 55.0, 0.0, 1.0)
    is_green_bg = (bg[1] - max(bg[0], bg[2])) > 40.0
    if is_green_bg:
        f = frames.astype(np.float32)
        g_dom = f[..., 1] - np.maximum(f[..., 0], f[..., 2])
        soft_green = np.clip((52.0 - g_dom) / 36.0, 0.0, 1.0)
        soft = np.minimum(soft, soft_green)
        candidate_all = (distance < 88.0) | (g_dom > 24.0)
    else:
        g_dom = None
        candidate_all = distance < 88.0

    result = np.ones(distance.shape, dtype=np.float32)
    border = np.zeros(distance.shape[1:], dtype=bool)
    border[0, :] = border[-1, :] = True
    border[:, 0] = border[:, -1] = True
    for index in range(len(frames)):
        candidate = candidate_all[index]
        seeds = border & candidate
        background = ndimage.binary_propagation(seeds, mask=candidate)
        result[index, background] = soft[index, background]
        if g_dom is not None:
            core = (g_dom[index] <= 16.0) & (result[index] > 0.05)
            core = ndimage.binary_closing(core, iterations=2)
            labeled, count = ndimage.label(core)
            if count > 0:
                sizes = np.bincount(labeled.ravel())
                sizes[0] = 0
                min_size = max(36, int(sizes.max() * 0.015))
                subject_core = (sizes >= min_size)[labeled]
                safe_zone = ndimage.binary_dilation(subject_core, iterations=8)
                stray_green = (~safe_zone) & (g_dom[index] > 24.0)
                result[index, stray_green] = 0.0
            # Remove strong green effects everywhere; dark green clothing is preserved.
            global_green_cut = np.clip((64.0 - g_dom[index]) / 20.0, 0.0, 1.0)
            result[index] = np.minimum(result[index], global_green_cut)
    result = ndimage.median_filter(result, size=(3, 1, 1), mode="nearest")
    for index in range(len(frames)):
        result[index] = ndimage.gaussian_filter(result[index], sigma=0.45)
    return result


def despill(frames: np.ndarray, alpha: np.ndarray, bg: np.ndarray) -> np.ndarray:
    out = frames.astype(np.float32).copy()
    dominant = int(np.argmax(bg))
    edge = (alpha > 0.0) & (alpha < 0.99)
    for frame_index in range(len(out)):
        mask = edge[frame_index]
        if not np.any(mask):
            continue
        if dominant == 1:
            limit = np.maximum(out[frame_index, ..., 0][mask], out[frame_index, ..., 2][mask]) + 4.0
            out[frame_index, ..., 1][mask] = np.minimum(out[frame_index, ..., 1][mask], limit)
        else:
            for channel in range(3):
                if channel == dominant:
                    continue
                out[frame_index, ..., dominant][mask] = np.minimum(
                    out[frame_index, ..., dominant][mask],
                    out[frame_index, ..., channel][mask] * 1.08 + 10.0,
                )
    return np.clip(out, 0, 255).astype(np.uint8)


def best_window(frames: np.ndarray) -> np.ndarray:
    if len(frames) <= WINDOW_FRAMES:
        return frames
    gray = frames.mean(axis=-1)
    motion = np.abs(np.diff(gray, axis=0)).mean(axis=(1, 2))
    scores = [float(motion[start:start + WINDOW_FRAMES - 1].mean()) for start in range(len(frames) - WINDOW_FRAMES + 1)]
    start = int(np.argmax(scores))
    return frames[start:start + WINDOW_FRAMES]


def crop_and_pad(frames: np.ndarray) -> np.ndarray:
    mask = np.any(frames[..., 3] > 18, axis=0)
    ys, xs = np.where(mask)
    if not len(xs):
        raise RuntimeError("Background removal produced an empty subject")
    margin = 12
    x0, x1 = max(0, int(xs.min()) - margin), min(frames.shape[2], int(xs.max()) + margin + 1)
    y0, y1 = max(0, int(ys.min()) - margin), min(frames.shape[1], int(ys.max()) + margin + 1)
    cropped = frames[:, y0:y1, x0:x1]
    result = np.zeros((len(frames), 256, 256, 4), dtype=np.uint8)
    for index, frame in enumerate(cropped):
        image = Image.fromarray(frame, "RGBA")
        image.thumbnail((256, 256), Image.Resampling.LANCZOS)
        x = (256 - image.width) // 2
        y = (256 - image.height) // 2
        result[index, y:y + image.height, x:x + image.width] = np.asarray(image)
    return result


def convert(source: Path, destination: Path) -> dict:
    frames = read_video(source)
    bg = background_color(frames)
    alpha = alpha_matte(frames, bg)
    clean = despill(frames, alpha, bg)
    alpha_u8 = np.clip(alpha * 255.0, 0, 255).astype(np.uint8)[..., None]
    rgba = np.concatenate([clean, alpha_u8], axis=-1)
    rgba = best_window(rgba)
    rgba = crop_and_pad(rgba)
    # Two-frame endpoint blend reduces the visible loop jump without ghosting the body.
    if len(rgba) >= 4:
        first = rgba[0].astype(np.float32)
        last = rgba[-1].astype(np.float32)
        rgba[0] = (first * 0.65 + last * 0.35).astype(np.uint8)
        rgba[-1] = (last * 0.65 + first * 0.35).astype(np.uint8)
    images = [Image.fromarray(frame, "RGBA") for frame in rgba]
    destination.parent.mkdir(parents=True, exist_ok=True)
    images[0].save(
        destination,
        format="WEBP",
        save_all=True,
        append_images=images[1:],
        duration=round(1000 / FPS),
        loop=0,
        quality=88,
        method=6,
        exact=False,
        background=(0, 0, 0, 0),
    )
    alpha_values = rgba[..., 3]
    return {
        "source": source.name,
        "output": destination.name,
        "background_rgb": [int(v) for v in bg],
        "frames": len(images),
        "fps": FPS,
        "transparent_percent": round(float((alpha_values < 8).mean() * 100.0), 2),
        "partial_alpha_percent": round(float(((alpha_values > 8) & (alpha_values < 248)).mean() * 100.0), 2),
        "mean_frame_difference": round(float(np.abs(np.diff(rgba.astype(np.float32), axis=0)).mean()), 3),
        "bytes": destination.stat().st_size,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    report = convert(args.source, args.destination)
    print(json.dumps(report, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
