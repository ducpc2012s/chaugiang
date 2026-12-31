#!/usr/bin/env python3
"""
CabiPro 4-Brand Wood-Board Catalog & Offline 3D PBR Texture Packfile Builder (M1 / F1-F7).

Crawls live official catalogs for all 4 Vietnamese wood-board brands:
  1. An Cường      (https://ancuong.com/)
  2. Gỗ Minh Long  (https://gominhlong.com/)
  3. Mộc Phát      (https://mocphat.com/)
  4. Ba Thanh      (https://bathanh.com.vn/)

Generates two embedded static artifacts:
  - baogia/static/textures.pack  (CBTP v1 binary packfile of deduplicated WebP maps, <= 9.5 MiB)
  - baogia/static/catalog.json   (deterministic SKU catalog + 6 featured SKUs + 47 legacy aliases)

Dependencies: Python 3.12 stdlib + Pillow + urllib3 (zero extra packages).
"""

from __future__ import annotations

import argparse
import concurrent.futures
import datetime
import hashlib
import html
from html.parser import HTMLParser
import io
import json
import math
import os
import random
import re
import shutil
import struct
import sys
import tempfile
import threading
import time
import unicodedata
from typing import Any
from urllib.parse import urljoin, urlparse

from PIL import Image, ImageChops, ImageFilter, ImageOps, ImageStat
import urllib3

# Guard against Pillow DecompressionBombWarning on Ba Thanh 14740x7370 solid JPEGs (108.6 MP).
Image.MAX_IMAGE_PIXELS = 200_000_000

MAX_PACK_BYTES = 9_961_472  # 9.5 MiB hard cap so CabiPro.msi stays ~10-15 MB
QUALITY_LADDER: list[tuple[int, int]] = [
    (78, 85),
    (74, 80),
    (70, 76),
    (66, 72),
    (62, 68),
]

VALID_BRANDS = {"An Cường", "Minh Long", "Mộc Phát", "Ba Thanh"}
VALID_SURFACES = {"melamine", "laminate", "acrylic", "veneer", "khac"}
VALID_PATTERNS = {"", "go", "goth", "da", "betong", "tra", "maicat", "vai", "kl"}
VALID_GROUPS = {"Vân gỗ", "Màu trơn", "Đá, bê tông", "Vải, kim loại", "Hiệu ứng khác"}
VALID_FINISHES = {
    "matte",
    "satin",
    "gloss",
    "supermatte",
    "textured",
    "metallic",
    "stone",
    "fabric",
    "pearl",
}
VALID_BOARDS = {"", "mdf17t", "mdf17v", "mfc18", "ply17", "lam18", "acr18", "ven18"}
VALID_EDGES = {"", "pvc1", "lam", "acr"}

BRAND_ORDER = {"An Cường": 0, "Minh Long": 1, "Mộc Phát": 2, "Ba Thanh": 3}
SURFACE_ORDER = {"melamine": 0, "laminate": 1, "acrylic": 2, "veneer": 3, "khac": 4}
SURF3 = {"melamine": "mel", "laminate": "lam", "acrylic": "acr", "veneer": "ven", "khac": "kha"}

ID_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
HEX_RE = re.compile(r"^#[0-9a-f]{6}$")
HASH16_RE = re.compile(r"^[0-9a-f]{16}$")

SOBEL_V_SMOOTH = ImageFilter.Kernel((3, 3), (0, 1, 0, 0, 2, 0, 0, 1, 0), scale=4, offset=0)
SOBEL_H_SMOOTH = ImageFilter.Kernel((3, 3), (0, 0, 0, 1, 2, 1, 0, 0, 0), scale=4, offset=0)

HEADERS = {
    "User-Agent": (
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 "
        "(KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
    ),
    "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,image/jpeg,*/*;q=0.8",
    "Accept-Language": "vi-VN,vi;q=0.9,en-US;q=0.8,en;q=0.7",
}

# Exact 47 legacy colors from baogia/src/scene.rs:1077-1125
LEGACY_47: list[tuple[str, str, str, str, str]] = [
    ("soi", "Vân sồi sáng", "#c8a06c", "go", "Vân gỗ"),
    ("soi-trang", "Vân sồi trắng", "#ddccb0", "go", "Vân gỗ"),
    ("tan-bi", "Vân tần bì", "#dcc7a4", "goth", "Vân gỗ"),
    ("thong", "Vân thông", "#d9b27c", "go", "Vân gỗ"),
    ("teak", "Vân teak", "#a66f3c", "goth", "Vân gỗ"),
    ("anh-dao", "Vân anh đào", "#a8643f", "go", "Vân gỗ"),
    ("tram", "Vân tràm", "#9c6b3f", "go", "Vân gỗ"),
    ("cam-xe", "Vân căm xe", "#7f3f26", "goth", "Vân gỗ"),
    ("huong", "Vân gỗ hương", "#93482f", "go", "Vân gỗ"),
    ("go-do", "Vân gõ đỏ", "#87452a", "go", "Vân gỗ"),
    ("oc-cho", "Vân óc chó", "#6a4530", "go", "Vân gỗ"),
    ("oc-cho-dam", "Vân óc chó đậm", "#4b3226", "goth", "Vân gỗ"),
    ("soi-xam", "Vân sồi xám", "#a3988a", "go", "Vân gỗ"),
    ("soi-khoi", "Vân sồi hun khói", "#5d5044", "go", "Vân gỗ"),
    ("mun", "Vân gỗ mun", "#33292a", "goth", "Vân gỗ"),
    ("trang", "Trắng", "#f3f1ec", "", "Màu trơn"),
    ("trang-am", "Trắng ấm", "#ece6da", "", "Màu trơn"),
    ("kem", "Kem", "#e9dfce", "", "Màu trơn"),
    ("be", "Be cát", "#d2c2aa", "", "Màu trơn"),
    ("xam-kem", "Xám be", "#b9afa1", "", "Màu trơn"),
    ("xam-nhat", "Xám nhạt", "#bdbcb8", "", "Màu trơn"),
    ("xam-dam", "Xám đậm", "#66686b", "", "Màu trơn"),
    ("den", "Đen", "#29292b", "", "Màu trơn"),
    ("hong-phan", "Hồng phấn", "#dfc3ba", "", "Màu trơn"),
    ("hong-dat", "Hồng đất", "#d3a797", "", "Màu trơn"),
    ("dat-nung", "Đất nung", "#b0613f", "", "Màu trơn"),
    ("do-dun", "Đỏ đun", "#6f2b2b", "", "Màu trơn"),
    ("vang-mu", "Vàng mù tạt", "#c4973f", "", "Màu trơn"),
    ("xanh-bac", "Xanh bạc hà", "#a8c0b2", "", "Màu trơn"),
    ("xanh-reu", "Xanh rêu", "#66745a", "", "Màu trơn"),
    ("xanh-la", "Xanh lá đậm", "#33493c", "", "Màu trơn"),
    ("xanh-khoi", "Xanh khói", "#8ea2ae", "", "Màu trơn"),
    ("co-vit", "Xanh cổ vịt", "#24535a", "", "Màu trơn"),
    ("xanh-than", "Xanh than", "#2e4056", "", "Màu trơn"),
    ("nau-dat", "Nâu đất", "#6d5443", "", "Màu trơn"),
    ("da-trang", "Vân đá trắng", "#eceae6", "da", "Đá, bê tông"),
    ("da-xam", "Vân đá xám", "#8f9091", "da", "Đá, bê tông"),
    ("da-marquina", "Vân đá đen", "#1f1f21", "da", "Đá, bê tông"),
    ("da-travertine", "Vân travertine", "#d6c7ae", "tra", "Đá, bê tông"),
    ("terrazzo", "Đá mài terrazzo", "#e4dfd6", "maicat", "Đá, bê tông"),
    ("be-tong", "Bê tông", "#a4a29d", "betong", "Đá, bê tông"),
    ("be-tong-dam", "Bê tông đậm", "#6c6b69", "betong", "Đá, bê tông"),
    ("vai-lanh", "Vân vải lanh", "#cdbfa9", "vai", "Vải, kim loại"),
    ("vai-xam", "Vân vải xám", "#8b8d8f", "vai", "Vải, kim loại"),
    ("nhom-xuoc", "Kim loại xước", "#b4b5b6", "kl", "Vải, kim loại"),
    ("dong-xuoc", "Đồng xước", "#a97c4f", "kl", "Vải, kim loại"),
    ("den-xuoc", "Kim loại đen", "#3b3b3d", "kl", "Vải, kim loại"),
]

FEATURED_ORDER = ["ac-388ev", "ac-440rl", "ac-101sh", "ac-parc01", "ac-lk4451", "ml-202sh"]


def log(msg: str) -> None:
    ts = datetime.datetime.now(datetime.timezone.utc).strftime("%H:%M:%S")
    try:
        print(f"[{ts}] {msg}", flush=True)
    except BrokenPipeError:
        pass


# ---------------------------------------------------------------------------
# String, Slug & Sorting Helpers
# ---------------------------------------------------------------------------

def clean_text(s: str) -> str:
    s = html.unescape(s or "")
    s = "".join(ch if ord(ch) >= 32 and ord(ch) != 127 else " " for ch in s)
    return " ".join(s.split())


def strip_vi(s: str) -> str:
    s = s.replace("Đ", "D").replace("đ", "d")
    nfkd = unicodedata.normalize("NFKD", s)
    return "".join(ch for ch in nfkd if not unicodedata.combining(ch))


def slugify_id(s: str) -> str:
    folded = strip_vi(s).lower()
    slug = re.sub(r"[^a-z0-9]+", "-", folded).strip("-")
    return slug or "item"


def natural_sort_key(s: str) -> list[tuple[int, Any]]:
    parts = re.split(r"(\d+)", s)
    out: list[tuple[int, Any]] = []
    for p in parts:
        if not p:
            continue
        if p.isdigit():
            out.append((0, int(p)))
        else:
            out.append((1, strip_vi(p).lower()))
    return out


def title_case_vi(s: str) -> str:
    words = clean_text(s).split()
    out = []
    for w in words:
        if w.upper() in {"ASH", "LU", "MW", "SGP", "HG"}:
            out.append(w.upper() if w.upper() != "ASH" else "Ash")
        else:
            out.append(w[0].upper() + w[1:].lower() if len(w) > 1 else w.upper())
    return " ".join(out)


def norm_url(url: str) -> str:
    return url.strip().rstrip("/").lower()


# ---------------------------------------------------------------------------
# HTTP Client with Per-Domain Concurrency, Retries, 404.html Guard & Disk Cache
# ---------------------------------------------------------------------------

class Soft404Error(RuntimeError):
    """Raised when a vendor URL redirects to a soft-404 page (non-retryable)."""


class HttpClient:
    def __init__(self, cache_dir: str) -> None:
        self.cache_dir = cache_dir
        self.http_cache_dir = os.path.join(cache_dir, "http")
        self.img_cache_dir = os.path.join(cache_dir, "img")
        os.makedirs(self.http_cache_dir, exist_ok=True)
        os.makedirs(self.img_cache_dir, exist_ok=True)

        self.pool = urllib3.PoolManager(
            num_pools=8,
            maxsize=24,
            headers=HEADERS,
            timeout=urllib3.Timeout(connect=10.0, read=25.0),
            # Follow legitimate 301/302 redirects while keeping explicit retry/backoff in fetch().
            retries=urllib3.Retry(
                connect=0,
                read=0,
                status=0,
                other=0,
                redirect=5,
                raise_on_redirect=False,
            ),
        )
        self.semaphores: dict[str, threading.Semaphore] = {
            "ancuong.com": threading.Semaphore(4),
            "gominhlong.com": threading.Semaphore(4),
            "mocphat.com": threading.Semaphore(8),
            "bathanh.com.vn": threading.Semaphore(6),
        }
        # Polite per-domain minimum interval between request starts (prevents Cloudflare 429 bursts).
        self._min_interval: dict[str, float] = {
            "ancuong.com": 0.15,
        }
        self._rate_lock = threading.Lock()
        self._next_allowed: dict[str, float] = {}
        self._url_locks_guard = threading.Lock()
        self._url_locks: dict[str, threading.Lock] = {}

    def _pace(self, domain: str) -> None:
        interval = self._min_interval.get(domain, 0.0)
        while True:
            with self._rate_lock:
                now = time.monotonic()
                nxt = self._next_allowed.get(domain, 0.0)
                if now >= nxt:
                    if interval > 0.0:
                        self._next_allowed[domain] = now + interval
                    return
                wait = nxt - now
            time.sleep(min(wait, 1.0))

    def _cooldown(self, domain: str, wait_s: float) -> None:
        with self._rate_lock:
            target = time.monotonic() + wait_s
            if target > self._next_allowed.get(domain, 0.0):
                self._next_allowed[domain] = target

    def _lock_for(self, key: str) -> threading.Lock:
        with self._url_locks_guard:
            lk = self._url_locks.get(key)
            if lk is None:
                lk = threading.Lock()
                self._url_locks[key] = lk
            return lk

    def _domain_of(self, url: str) -> str:
        host = (urlparse(url).hostname or "").lower()
        if host.startswith("www."):
            host = host[4:]
        return host

    def _sem_for(self, domain: str) -> threading.Semaphore:
        return self.semaphores.get(domain) or self.semaphores["bathanh.com.vn"]

    def _atomic_write_bytes(self, path: str, data: bytes) -> None:
        tmp = f"{path}.{threading.get_ident()}.part"
        with open(tmp, "wb") as f:
            f.write(data)
        os.replace(tmp, path)

    def fetch(self, url: str, *, expect_image: bool = False, polite_sleep: bool = False) -> tuple[bytes, dict[str, str]]:
        domain = self._domain_of(url)
        cache_root = self.img_cache_dir if expect_image else self.http_cache_dir
        h = hashlib.sha256(url.encode("utf-8")).hexdigest()
        data_path = os.path.join(cache_root, f"{h}.bin")
        meta_path = os.path.join(cache_root, f"{h}.json")

        lk = self._lock_for(f"{'img' if expect_image else 'http'}:{h}")
        with lk:
            if os.path.isfile(data_path):
                with open(data_path, "rb") as f:
                    cached = f.read()
                meta: dict[str, str] = {}
                if os.path.isfile(meta_path):
                    with open(meta_path, "r", encoding="utf-8") as mf:
                        meta = json.load(mf)
                return cached, meta

            max_attempts = 16 if domain == "ancuong.com" else (6 if domain == "gominhlong.com" else 5)
            last_err: Exception | None = None
            sem = self._sem_for(domain)

            for attempt in range(1, max_attempts + 1):
                try:
                    self._pace(domain)
                    if polite_sleep and domain == "gominhlong.com":
                        time.sleep(random.uniform(0.05, 0.14))
                    with sem:
                        resp = self.pool.request(
                            "GET",
                            url,
                            redirect=True,
                            timeout=urllib3.Timeout(connect=10.0, read=30.0 if domain == "gominhlong.com" else 25.0),
                        )
                    final_url = resp.geturl() or url
                    final_path = urlparse(final_url).path.rstrip("/").lower()
                    if final_path == "404.html" or final_path.endswith("/404.html"):
                        raise Soft404Error(f"Soft 404 redirect to {final_url} for {url}")
                    if resp.status == 429:
                        ra = resp.headers.get("Retry-After", "").strip()
                        try:
                            wait_s = max(3.0, min(45.0, float(ra)))
                        except ValueError:
                            wait_s = min(30.0, 5.0 * attempt)
                        self._cooldown(domain, wait_s)
                        raise RuntimeError(f"HTTP 429 for {url} (cooldown {wait_s:.1f}s)")
                    if resp.status != 200:
                        raise RuntimeError(f"HTTP {resp.status} for {url}")

                    body = resp.data
                    ctype = (resp.headers.get("Content-Type") or "").lower()
                    if expect_image:
                        if not ctype.startswith("image/"):
                            raise RuntimeError(f"Non-image Content-Type '{ctype}' for {url}")
                        if len(body) < 24:
                            raise RuntimeError(f"Image payload too small ({len(body)} B) for {url}")
                        # Verify decodability and non-trivial dimensions immediately before caching.
                        decoded = decode_rgb(body)
                        if decoded.width < 32 or decoded.height < 32:
                            raise RuntimeError(
                                f"Decoded image too small ({decoded.width}x{decoded.height}) for {url}"
                            )

                    meta_out = {
                        "content_type": ctype,
                        "final_url": resp.geturl() or url,
                        "x_wp_total": resp.headers.get("X-WP-Total", ""),
                        "x_wp_totalpages": resp.headers.get("X-WP-TotalPages", ""),
                    }
                    self._atomic_write_bytes(data_path, body)
                    self._atomic_write_bytes(meta_path, json.dumps(meta_out).encode("utf-8"))
                    return body, meta_out
                except Soft404Error:
                    raise
                except Exception as exc:
                    last_err = exc
                    if attempt < max_attempts:
                        if "HTTP 429" in str(exc):
                            time.sleep(random.uniform(0.2, 0.8))  # _pace() handles shared domain cooldown
                        else:
                            base_wait = (1.5 * attempt) if domain == "gominhlong.com" else (0.7 * (2 ** (attempt - 1)))
                            time.sleep(min(12.0, base_wait + random.uniform(0.1, 0.5)))

            raise RuntimeError(f"Failed fetching {url} after {max_attempts} attempts: {last_err}")

    def get_text(self, url: str, *, polite_sleep: bool = True) -> tuple[str, dict[str, str]]:
        data, meta = self.fetch(url, expect_image=False, polite_sleep=polite_sleep)
        return data.decode("utf-8", "replace"), meta

    def get_json(self, url: str) -> tuple[Any, dict[str, str]]:
        data, meta = self.fetch(url, expect_image=False, polite_sleep=False)
        return json.loads(data.decode("utf-8")), meta

    def get_image(self, url: str) -> bytes:
        data, _ = self.fetch(url, expect_image=True, polite_sleep=False)
        return data


# ---------------------------------------------------------------------------
# Image Pipeline Helpers (Pure Python 3.12 + Pillow 13.0)
# ---------------------------------------------------------------------------

def decode_rgb(raw_bytes: bytes) -> Image.Image:
    """Decode JPEG/WebP/PNG to opaque 8-bit RGB, drafting huge JPEGs and honoring EXIF orientation."""
    with Image.open(io.BytesIO(raw_bytes)) as im:
        if im.format == "JPEG" and max(im.size) > 2048:
            # Prevents 325 MB RAM spike on Ba Thanh 14740x7370 solid JPEGs.
            im.draft("RGB", (1024, 512))
        im.load()
        im = ImageOps.exif_transpose(im)
        if im.mode == "RGB":
            return im.copy()
        if im.mode in ("RGBA", "LA") or (im.mode == "P" and "transparency" in im.info):
            rgba = im.convert("RGBA")
            bg = Image.new("RGB", rgba.size, (255, 255, 255))
            bg.paste(rgba, mask=rgba.getchannel("A"))
            return bg
        return im.convert("RGB")


def center_crop(im: Image.Image, frac: float) -> Image.Image:
    w, h = im.size
    cw = max(1, int(round(w * frac)))
    ch = max(1, int(round(h * frac)))
    x0 = (w - cw) // 2
    y0 = (h - ch) // 2
    return im.crop((x0, y0, x0 + cw, y0 + ch))


def center_square(im: Image.Image) -> Image.Image:
    w, h = im.size
    side = min(w, h)
    x0 = (w - side) // 2
    y0 = (h - side) // 2
    return im.crop((x0, y0, x0 + side, y0 + side))


def sample_color_stats(rgb: Image.Image) -> tuple[str, float, float]:
    """
    Returns (median_hex '#rrggbb', luma_sd, center_median_luma) over center-50% crop (0.25..0.75).
    Center-50% is 100% immune to Ba Thanh SC 009MW..015MW bottom-left watermarks and GML border vignettes.
    """
    c = center_crop(rgb, 0.50)
    hist = c.histogram()
    total = c.width * c.height
    half = total // 2
    med: list[int] = []
    for ch in range(3):
        off = ch * 256
        acc = 0
        if total & 1:
            target = half + 1
            for v in range(256):
                acc += hist[off + v]
                if acc >= target:
                    med.append(v)
                    break
        else:
            t1, t2 = half, half + 1
            v1 = None
            for v in range(256):
                acc += hist[off + v]
                if v1 is None and acc >= t1:
                    v1 = v
                if acc >= t2:
                    assert v1 is not None
                    med.append((v1 + v) // 2)
                    break
    hex_str = f"#{med[0]:02x}{med[1]:02x}{med[2]:02x}"
    med_luma = 0.299 * med[0] + 0.587 * med[1] + 0.114 * med[2]
    luma_sd = float(ImageStat.Stat(c.convert("L")).stddev[0])
    return hex_str, luma_sd, med_luma


def _luma_line_stats(line: bytes) -> tuple[float, float, float, float]:
    """Returns (mean_luma, sd_luma, frac_ge_225, frac_ge_218) for a 1px grayscale line."""
    n = len(line)
    if n <= 0:
        return 0.0, 0.0, 0.0, 0.0
    s1 = 0
    s2 = 0
    c225 = 0
    c218 = 0
    for v in line:
        s1 += v
        s2 += v * v
        if v >= 218:
            c218 += 1
            if v >= 225:
                c225 += 1
    mean = s1 / n
    var = max(0.0, (s2 / n) - (mean * mean))
    return mean, math.sqrt(var), c225 / n, c218 / n


def trim_white_borders(rgb: Image.Image, center_med_luma: float) -> tuple[Image.Image, bool]:
    """
    Auto-trim white/bright outer border strips on patterned swatches when center_med_luma < 230
    (capped at <= 15% per side, sparing light/white surfaces). Triggers on EITHER:
      1. Luma-based white border (immune to WebP 4:2:0 chroma bleed):
         outer line >85% pixels >=225 and mean >=235; continues while >80% >=218 and mean >=225 (+1px shave).
      2. Sharp bright 1px-2px uniform outer border discontinuity (within first 3px):
         line mean_luma - inner_ref(4..10) >= 40.0 and line luma_sd < 25.0 (+1px shave).
    """
    if center_med_luma >= 230.0:
        return rgb, False
    w, h = rgb.size
    if w < 48 or h < 48:
        return rgb, False

    max_x = int(w * 0.15)
    max_y = int(h * 0.15)
    raw_l = rgb.convert("L").tobytes()

    def scan(get_line, limit: int, dim: int) -> int:
        # Criterion 1: Luma-based white border (immune to WebP 4:2:0 chroma bleed)
        trim_white = 0
        m0, _, f225_0, _ = _luma_line_stats(get_line(0))
        if f225_0 > 0.85 and m0 >= 235.0:
            k = 1
            while k < limit:
                mk, _, _, f218_k = _luma_line_stats(get_line(k))
                if f218_k > 0.80 and mk >= 225.0:
                    k += 1
                else:
                    break
            trim_white = min(limit, k + 1)

        # Criterion 2: Sharp bright 1px-2px uniform outer border discontinuity (within first 3px)
        trim_disc = 0
        inner_end = min(10, dim)
        if inner_end > 4:
            inner_sum = 0
            inner_cnt = 0
            for j in range(4, inner_end):
                ln = get_line(j)
                inner_sum += sum(ln)
                inner_cnt += len(ln)
            inner_ref = (inner_sum / inner_cnt) if inner_cnt > 0 else 255.0

            last_disc = -1
            for k in range(min(3, limit)):
                mk, sdk, _, _ = _luma_line_stats(get_line(k))
                if (mk - inner_ref) >= 40.0 and sdk < 25.0:
                    last_disc = k
            if last_disc >= 0:
                trim_disc = min(limit, last_disc + 2)

        return max(trim_white, trim_disc)

    left = scan(lambda x: raw_l[x::w], max_x, w)
    right = scan(lambda x: raw_l[(w - 1 - x) :: w], max_x, w)
    top = scan(lambda y: raw_l[y * w : (y + 1) * w], max_y, h)
    bottom = scan(lambda y: raw_l[(h - 1 - y) * w : (h - y) * w], max_y, h)

    if left == 0 and right == 0 and top == 0 and bottom == 0:
        return rgb, False
    if (w - left - right) < 32 or (h - top - bottom) < 32:
        return rgb, False
    return rgb.crop((left, top, w - right, h - bottom)), True


def gradient_ratio(rgb: Image.Image, max_side: int = 256) -> float:
    """
    Pure-Pillow C-Sobel sum(|Sobel_x|) / sum(|Sobel_y|) on center-70% crop uniformly scaled to <= 256px
    using area-averaging BOX resampling (prevents fine-grain aliasing on e.g. 1000x500 Wenge veneer).
      - dx/dy < 0.80 => horizontal lines/grain (rotate 90 deg for Three.js V axis)
      - dx/dy > 1.25 => vertical lines/grain (already aligned along V axis)
    """
    gray = center_crop(rgb, 0.70).convert("L")
    w, h = gray.size
    scale = min(1.0, max_side / max(w, h))
    nw = max(8, int(round(w * scale)))
    nh = max(8, int(round(h * scale)))
    g = gray if (nw == w and nh == h) else gray.resize((nw, nh), Image.Resampling.BOX)
    gv = g.filter(SOBEL_V_SMOOTH)
    gh = g.filter(SOBEL_H_SMOOTH)
    dx_im = ImageChops.difference(gv.crop((2, 1, nw, nh - 1)), gv.crop((0, 1, nw - 2, nh - 1)))
    dy_im = ImageChops.difference(gh.crop((1, 2, nw - 1, nh)), gh.crop((1, 0, nw - 1, nh - 2)))
    dx = ImageStat.Stat(dx_im).sum[0]
    dy = ImageStat.Stat(dy_im).sum[0]
    if dy < 1e-6:
        return 1.0 if dx < 1e-6 else 10.0
    return dx / dy


WOOD_PATTERNS = {"go", "goth"}
DIRECTIONAL_SQUARE_PATTERNS = {"go", "goth", "kl"}


def normalize_patterned_image(rgb: Image.Image, pattern: str) -> tuple[Image.Image, int, float]:
    """
    Applies the Orientation & Aspect Matrix (aligned with PROJECT.md:16):
      - Case 1:  Landscape 2:1 (w/h >= 1.5) wood, dx/dy < 0.80 -> ROTATE_90 -> 256x512 (aspect=2)
      - Case 2:  Landscape 2:1 (w/h >= 1.5) wood, dx/dy >= 0.80 -> center_square -> 256x256 (aspect=1)
      - Case 3a: Landscape 2:1 non-wood full sheet (da/betong/tra/maicat/vai/kl), dx/dy < 1.35 -> ROTATE_90 -> 256x512 (aspect=2)
      - Case 3b: Landscape 2:1 non-wood full sheet, dx/dy >= 1.35 -> center_square -> 256x256 (aspect=1)
      - Case 6/6b: Portrait 1:2 (h/w >= 1.5) -> 256x512 (aspect=2), or center_square(ROTATE_90)->256x256 if wood & dx/dy < 0.80
      - Case 4/5: Square ~1:1 -> ROTATE_90 if wood & dx/dy < 0.85 (or kl & dx/dy < 0.80) -> 256x256 (aspect=1)
    """
    w, h = rgb.size
    ar = w / h
    g = gradient_ratio(rgb, max_side=256)
    if pattern in WOOD_PATTERNS:
        # Dual-scale woodgrain check: 256px resolves fine Wenge grain (ac-ven-vht-67),
        # while 128px denoises 1px WebP grain on low-contrast dark wood (mp-mel-0338).
        g = min(g, gradient_ratio(rgb, max_side=128))
    resamp = Image.Resampling.LANCZOS

    if ar >= 1.5:
        if pattern in WOOD_PATTERNS:
            if g < 0.80:
                out = rgb.transpose(Image.Transpose.ROTATE_90).resize((256, 512), resamp)
                return out, 2, g
            out = center_square(rgb).resize((256, 256), resamp)
            return out, 1, g
        # All non-wood 2:1 full sheets (da, betong, tra, maicat, vai, kl): preserve 256x512 unless strongly vertical
        if g < 1.35:
            out = rgb.transpose(Image.Transpose.ROTATE_90).resize((256, 512), resamp)
            return out, 2, g
        out = center_square(rgb).resize((256, 256), resamp)
        return out, 1, g

    if (h / w) >= 1.5:
        if pattern in WOOD_PATTERNS and g < 0.80:
            out = center_square(rgb.transpose(Image.Transpose.ROTATE_90)).resize((256, 256), resamp)
            return out, 1, g
        return rgb.resize((256, 512), resamp), 2, g

    # Square / near-square (0.67 < w/h < 1.5, e.g. GML 400x400, MP 305x305, BT 47 1024x758)
    base = center_square(rgb) if (max(w, h) / min(w, h)) > 1.15 else rgb
    sq_thr = 0.85 if pattern in WOOD_PATTERNS else 0.80
    if pattern in DIRECTIONAL_SQUARE_PATTERNS and g < sq_thr:
        base = base.transpose(Image.Transpose.ROTATE_90)
    return base.resize((256, 256), resamp), 1, g


# ---------------------------------------------------------------------------
# Brand 1: An Cường (https://ancuong.com/)
# ---------------------------------------------------------------------------

class AnCuongParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.cards: list[dict[str, Any]] = []
        self._in_box = False
        self._box_depth = 0
        self._cur: dict[str, Any] = {}
        self._cap_tag: str | None = None
        self._cap_buf: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        ad = {k.lower(): (v or "") for k, v in attrs}
        if not self._in_box:
            if tag == "div" and "product-box" in ad.get("class", "").split():
                self._in_box = True
                self._box_depth = 1
                self._cur = {
                    "options": set(ad.get("data-options", "").split()),
                    "img": "",
                    "h2": "",
                    "h3": "",
                    "href": "",
                }
            return

        if tag == "div":
            self._box_depth += 1
        elif tag == "img" and not self._cur["img"]:
            src = ad.get("data-src") or ad.get("src") or ""
            if src:
                self._cur["img"] = src.strip()
        elif tag == "a" and not self._cur["href"]:
            href = ad.get("href", "").strip()
            if href:
                self._cur["href"] = href
        elif tag in ("h2", "h3"):
            self._cap_tag = tag
            self._cap_buf = []

    def handle_data(self, data: str) -> None:
        if self._in_box and self._cap_tag:
            self._cap_buf.append(data)

    def handle_endtag(self, tag: str) -> None:
        if not self._in_box:
            return
        if self._cap_tag == tag:
            self._cur[tag] = clean_text("".join(self._cap_buf))
            self._cap_tag = None
            self._cap_buf = []
        elif tag == "div":
            self._box_depth -= 1
            if self._box_depth <= 0:
                self.cards.append(self._cur)
                self._in_box = False
                self._cur = {}


def crawl_ancuong(client: HttpClient) -> list[dict[str, Any]]:
    log("Crawling An Cường (4 surface lines)...")
    pages = [
        ("melamine", "https://ancuong.com/melamine.html"),
        ("laminate", "https://ancuong.com/laminate.html"),
        ("acrylic", "https://ancuong.com/acrylic.html"),
        ("veneer", "https://ancuong.com/veneer.html"),
    ]
    raw_items: list[dict[str, Any]] = []
    seen_hrefs: set[str] = set()

    for surface, url in pages:
        body, _ = client.get_text(url)
        parser = AnCuongParser()
        parser.feed(body)
        count_before = len(raw_items)
        for card in parser.cards:
            opts: set[str] = card["options"]
            img = urljoin(url, card["img"]) if card["img"] else ""
            if not opts or "/products/products-thumb/" not in img:
                continue
            href = urljoin(url, card["href"]) if card["href"] else ""
            href_key = norm_url(href) if href else f"{surface}:{card['h2']}:{img}"
            if href_key in seen_hrefs:
                continue
            seen_hrefs.add(href_key)

            h2 = clean_text(card["h2"])
            h3 = clean_text(card["h3"])
            if surface == "melamine":
                sku = re.sub(r"^MFC\s*-\s*", "", h2, flags=re.I)
            elif surface == "acrylic":
                sku = re.sub(r"^ACRYLIC\s+", "", h2, flags=re.I)
            elif surface == "veneer":
                sku = re.sub(r"^VENEER\s+", "", h2, flags=re.I)
            else:
                sku = h2
            sku = clean_text(sku)
            name = h3 or sku

            # Subline (strict precedence per Spec Miner §3.2)
            if surface == "melamine":
                subline = "Lacquered Melamine" if "option-789" in opts else "Melamine"
            elif surface == "laminate":
                if "option-536" in opts:
                    subline = "Lacquered Laminate"
                elif "option-535" in opts:
                    subline = "Formica Laminate"
                elif "option-537" in opts:
                    subline = "Laminate IMO"
                elif "option-534" in opts:
                    subline = "Kingdom Basic"
                else:
                    subline = "Laminate Kingdom"
            elif surface == "acrylic":
                if "option-539" in opts:
                    subline = "Sky Lux Acrylic"
                elif "option-540" in opts:
                    subline = "High Gloss Acrylic"
                elif "option-541" in opts:
                    subline = "Acrylic Basic"
                elif "option-542" in opts:
                    subline = "Matte Acrylic"
                else:
                    subline = "Acrylic"
            else:  # veneer
                if "option-704" in opts:
                    subline = "Veneer Tự Nhiên"
                elif "option-706" in opts:
                    subline = "Veneer Marquetry"
                else:
                    subline = "Veneer Kỹ Thuật"

            # Pattern & Group (strict precedence: option-623 BEFORE option-578!)
            h3_low = name.lower()
            if "option-577" in opts:
                pattern, group = "", "Màu trơn"
            elif "option-575" in opts:
                group = "Vân gỗ"
                if opts & {"option-849", "option-587", "option-606", "option-608"}:
                    pattern = "goth"
                else:
                    pattern = "go"
            elif "option-576" in opts:
                pattern, group = "vai", "Vải, kim loại"
            elif "option-623" in opts:
                pattern, group = "kl", "Vải, kim loại"
            elif "option-578" in opts:
                group = "Đá, bê tông"
                if "option-620" in opts or "terrazzo" in h3_low:
                    pattern = "maicat"
                elif "travertine" in h3_low or "traver tine" in h3_low:
                    pattern = "tra"
                elif (opts & {"option-617", "option-618", "option-622"}) or any(
                    k in h3_low for k in ("concrete", "cement", "corten")
                ):
                    pattern = "betong"
                else:
                    pattern = "da"
            elif "option-579" in opts:
                group = "Hiệu ứng khác"
                if "option-624" in opts or "brushed" in h3_low:
                    pattern = "kl"
                else:
                    pattern = "maicat"
            else:
                pattern, group = "maicat", "Hiệu ứng khác"

            # Finish (strict precedence)
            if "option-624" in opts:
                finish = "pearl"
            elif "option-623" in opts:
                finish = "metallic"
            elif "option-638" in opts or (surface == "acrylic" and "option-639" not in opts):
                finish = "gloss"
            elif opts & {"option-640", "option-789", "option-536"}:
                finish = "supermatte"
            elif "option-639" in opts:
                finish = "matte"
            elif "option-580" in opts:
                finish = "textured"
            elif "option-581" in opts:
                finish = "satin"
            elif pattern == "vai":
                finish = "fabric"
            elif pattern in ("da", "betong", "tra", "maicat"):
                finish = "stone"
            elif surface == "veneer":
                finish = "textured"
            else:
                finish = "matte"

            raw_items.append(
                {
                    "brand": "An Cường",
                    "surface": surface,
                    "subline": subline,
                    "sku": sku,
                    "name": name,
                    "group": group,
                    "pattern": pattern,
                    "finish": finish,
                    "img_url": img,
                    "href": href,
                    "options": opts,
                }
            )
        log(f"  An Cường {surface}: {len(raw_items) - count_before} SKUs")

    # Deterministic ID assignment with collision disambiguation (e.g. ACRYLIC PARC 100).
    base_counts: dict[tuple[str, str], int] = {}
    for it in raw_items:
        key = (it["surface"], slugify_id(it["sku"]))
        base_counts[key] = base_counts.get(key, 0) + 1

    subline_short = {
        "Sky Lux Acrylic": "skylux",
        "High Gloss Acrylic": "hg",
        "Acrylic Basic": "basic",
        "Matte Acrylic": "matte",
        "Lacquered Melamine": "lac",
        "Lacquered Laminate": "lac",
        "Formica Laminate": "formica",
        "Laminate IMO": "imo",
        "Kingdom Basic": "basic",
        "Laminate Kingdom": "lk",
    }
    used_ids: set[str] = set()
    for it in raw_items:
        s3 = SURF3[it["surface"]]
        sku_slug = slugify_id(it["sku"])
        if base_counts[(it["surface"], sku_slug)] == 1:
            cid = f"ac-{s3}-{sku_slug}"
        else:
            st = subline_short.get(it["subline"], slugify_id(it["subline"]))
            cid = f"ac-{s3}-{st}-{sku_slug}"
            if cid in used_ids:
                m = re.search(r"/(\d+)\.html", it["href"])
                suffix = m.group(1) if m else str(len(used_ids))
                cid = f"{cid}-{suffix}"
        used_ids.add(cid)
        it["id"] = cid

    log(f"An Cường total: {len(raw_items)} SKUs")
    return raw_items


# ---------------------------------------------------------------------------
# Brand 2: Gỗ Minh Long (https://gominhlong.com/)
# ---------------------------------------------------------------------------

class GmlListParser(HTMLParser):
    """Parses Gỗ Minh Long cards robustly despite whitespace around '=' (src ="...")."""

    def __init__(self, base_path: str = "") -> None:
        super().__init__(convert_charrefs=True)
        self.base_path = base_path.rstrip("/").lower()
        self.cards: list[dict[str, str]] = []
        self.max_page = 1
        self._in_figure = False
        self._cur_href = ""
        self._cur_title = ""
        self._cur_img = ""

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        ad = {k.lower(): (v or "") for k, v in attrs}
        if tag == "a":
            href = ad.get("href", "").strip()
            href_path = urlparse(href).path.rstrip("/").lower()
            m_pg = re.search(r"/page/(\d+)$", href_path)
            if m_pg and (not self.base_path or href_path.startswith(self.base_path + "/page/")):
                self.max_page = max(self.max_page, int(m_pg.group(1)))
            if self._in_figure and href and not self._cur_href:
                self._cur_href = href
                self._cur_title = clean_text(ad.get("title", ""))
        elif tag == "figure" and "product_image" in ad.get("class", "").split():
            self._in_figure = True
            self._cur_href = ""
            self._cur_title = ""
            self._cur_img = ""
        elif tag == "img" and self._in_figure and not self._cur_img:
            srcset = (ad.get("srcset") or ad.get("data-srcset") or "").strip()
            if srcset:
                # Take first URL before any width descriptor
                first = srcset.split(",")[0].strip().split()[0]
                self._cur_img = first
            else:
                self._cur_img = (ad.get("src") or ad.get("data-src") or "").strip()
            if not self._cur_title:
                self._cur_title = clean_text(ad.get("alt", ""))

    def handle_endtag(self, tag: str) -> None:
        if tag == "figure" and self._in_figure:
            self._in_figure = False
            if self._cur_href:
                self.cards.append(
                    {
                        "href": self._cur_href,
                        "title": self._cur_title,
                        "img": self._cur_img,
                    }
                )


class GmlColorFilterParser(HTMLParser):
    """Extracts official Vietnamese color tone filters inside #m-color_id."""

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.tones: list[tuple[str, str]] = []  # (url, Vietnamese title)
        self._in_color_box = False
        self._div_depth = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        ad = {k.lower(): (v or "") for k, v in attrs}
        if not self._in_color_box:
            if tag == "div" and ad.get("id") == "m-color_id":
                self._in_color_box = True
                self._div_depth = 1
            return
        if tag == "div":
            self._div_depth += 1
        elif tag == "a":
            href = ad.get("href", "").strip()
            title = clean_text(ad.get("title", ""))
            if href and title and "/be-mat/" in href:
                self.tones.append((href, title))

    def handle_endtag(self, tag: str) -> None:
        if self._in_color_box and tag == "div":
            self._div_depth -= 1
            if self._div_depth <= 0:
                self._in_color_box = False


def _gml_crawl_listing(
    client: HttpClient, base_url: str, executor: concurrent.futures.ThreadPoolExecutor
) -> tuple[list[dict[str, str]], str]:
    """Crawls all pages of a Gỗ Minh Long listing URL; returns (cards, page1_html)."""
    url1 = base_url.rstrip("/") + "/"
    base_path = urlparse(url1).path.rstrip("/")
    html1, _ = client.get_text(url1, polite_sleep=True)
    p1 = GmlListParser(base_path)
    p1.feed(html1)
    cards = list(p1.cards)
    if p1.max_page > 1:
        urls = [f"{url1}page/{pg}/" for pg in range(2, p1.max_page + 1)]
        futs = [executor.submit(client.get_text, u, polite_sleep=True) for u in urls]
        for fut in futs:
            body, _ = fut.result()
            pp = GmlListParser(base_path)
            pp.feed(body)
            cards.extend(pp.cards)
    return cards, html1


def crawl_minhlong(client: HttpClient) -> list[dict[str, Any]]:
    log("Crawling Gỗ Minh Long (master + surfaces + sublines + patterns + tones, max_workers=4)...")
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as ex:
        # 1. Master listing (/be-mat/, 33 pages)
        master_cards, page1_html = _gml_crawl_listing(client, "https://gominhlong.com/be-mat/", ex)
        master: dict[str, dict[str, str]] = {}
        for c in master_cards:
            full_href = urljoin("https://gominhlong.com/", c["href"])
            key = norm_url(full_href)
            if key not in master:
                master[key] = {
                    "href": full_href,
                    "title": c["title"],
                    "img": urljoin("https://gominhlong.com/", c["img"]) if c["img"] else "",
                }
        log(f"  Gỗ Minh Long master (/be-mat/): {len(master)} unique SKUs")

        # Extract official Vietnamese color tone filters dynamically from #m-color_id
        cfp = GmlColorFilterParser()
        cfp.feed(page1_html)
        color_tones: list[tuple[str, str]] = []
        seen_tone_urls: set[str] = set()
        for turl, tname in cfp.tones:
            full_turl = urljoin("https://gominhlong.com/", turl)
            nk = norm_url(full_turl)
            if nk not in seen_tone_urls:
                seen_tone_urls.add(nk)
                color_tones.append((full_turl, tname))

        def merge_card_into_master(c: dict[str, str]) -> str:
            full_h = urljoin("https://gominhlong.com/", c["href"])
            k = norm_url(full_h)
            img_u = urljoin("https://gominhlong.com/", c["img"]) if c["img"] else ""
            if k not in master:
                if img_u:
                    master[k] = {"href": full_h, "title": c["title"], "img": img_u}
            elif not master[k]["img"] and img_u:
                master[k]["img"] = img_u
            return k

        # 2. Surfaces, sublines, patterns & species
        filter_urls: dict[str, str] = {
            "surf_melamine": "https://gominhlong.com/tam-vat-lieu-phu-melamine/",
            "surf_laminate": "https://gominhlong.com/catania-laminates/",
            "surf_metallica": "https://gominhlong.com/laminate-kim-loai/",
            "surf_acrylic": "https://gominhlong.com/acrylic/",
            "sub_vso": "https://gominhlong.com/v-so-1/",
            "sub_sgp": "https://gominhlong.com/tam-sgp/",
            "sub_ballad": "https://gominhlong.com/be-mat/ballad-laminates-dlt/",
            # Primary patterns
            "pat_vango": "https://gominhlong.com/be-mat/van-go-dlt/",
            "pat_donsac": "https://gominhlong.com/be-mat/mau-don-sac-dlt/",
            "pat_kimloai": "https://gominhlong.com/be-mat/kim-loai-dlt/",
            "pat_trangtri": "https://gominhlong.com/be-mat/van-trang-tri-dlt/",
            "pat_decors": "https://gominhlong.com/be-mat/decors-dlt/",
            # Decorative sub-patterns
            "pat_vanvai": "https://gominhlong.com/be-mat/van-vai-dlt/",
            "pat_vanda": "https://gominhlong.com/be-mat/van-da-dlt/",
            "pat_vanbeton": "https://gominhlong.com/be-mat/van-beton-dlt/",
            "pat_hoala": "https://gominhlong.com/be-mat/van-hoa-la-dlt/",
            "pat_trangtri_khac": "https://gominhlong.com/be-mat/van-trang-tri-khac-dlt/",
            # Metallica sub-patterns
            "mt_giset": "https://gominhlong.com/be-mat/gi-set-trang-tri-dlt/",
            "mt_vankimloai": "https://gominhlong.com/be-mat/van-kim-loai-dlt/",
            "mt_songnuoc": "https://gominhlong.com/be-mat/song-nuoc-dlt/",
            "mt_bongguong": "https://gominhlong.com/be-mat/bong-guong-dlt/",
        }

        species_slugs: list[tuple[str, str]] = [
            ("van-go-soi-dlt", "Gỗ Sồi"),
            ("van-go-oc-cho-dlt", "Gỗ Óc chó"),
            ("van-go-du-dlt", "Gỗ Du"),
            ("van-hoang-dan-dlt", "Hoàng Đàn"),
            ("van-go-tan-bi-dlt", "Tần Bì"),
            ("van-tan-bi-dlt", "Tần Bì"),
            ("van-cam-lai-dlt", "Cẩm Lai"),
            ("van-go-teak-dlt", "Gỗ Teak"),
            ("van-go-cherry-dlt", "Gỗ Cherry"),
            ("van-go-thong-dlt", "Gỗ Thông"),
            ("van-go-de-gai-dlt", "Dẻ Gai"),
            ("van-go-phong-dlt", "Gỗ Phong"),
            ("van-go-bach-duong-dlt", "Bạch Dương"),
            ("van-nanmu-dlt", "Gỗ Nanmu"),
            ("van-go-cork-dlt", "Gỗ Cork"),
        ]
        for sp_slug, _ in species_slugs:
            filter_urls[f"sp:{sp_slug}"] = f"https://gominhlong.com/be-mat/{sp_slug}/"

        # Two-phase flat parallel fetch across all filters + color tones (strictly max_workers=4, zero nested deadlock)
        all_filter_jobs: list[tuple[str, str, bool]] = [
            (k, u.rstrip("/") + "/", True) for k, u in filter_urls.items()
        ]
        for idx_t, (turl, _tlabel) in enumerate(color_tones):
            all_filter_jobs.append((f"tone:{idx_t}", turl.rstrip("/") + "/", False))

        def fetch_one_gml_page(url: str, base_path: str) -> tuple[list[dict[str, str]], int]:
            body, _ = client.get_text(url, polite_sleep=True)
            pp = GmlListParser(base_path)
            pp.feed(body)
            return pp.cards, pp.max_page

        # Phase A: page 1 of every filter URL concurrently
        p1_futs = {}
        for key, url1, required in all_filter_jobs:
            bp = urlparse(url1).path.rstrip("/")
            p1_futs[ex.submit(fetch_one_gml_page, url1, bp)] = (key, url1, bp, required)

        pages_by_key: dict[str, dict[int, list[dict[str, str]]]] = {k: {} for k, _, _ in all_filter_jobs}
        extra_page_jobs: list[tuple[str, int, str, str, bool]] = []
        for fut in concurrent.futures.as_completed(p1_futs):
            key, url1, bp, required = p1_futs[fut]
            try:
                cards, max_pg = fut.result()
                pages_by_key[key][1] = cards
                for pg in range(2, max_pg + 1):
                    extra_page_jobs.append((key, pg, f"{url1}page/{pg}/", bp, required))
            except Exception as exc:
                if required:
                    raise
                log(f"  [warn] GML tone filter {url1} skipped: {exc}")

        # Phase B: all pagination pages 2..max_pg concurrently (aggregated in deterministic page order)
        if extra_page_jobs:
            p2_futs = {
                ex.submit(fetch_one_gml_page, u, bp): (key, pg, u, required)
                for key, pg, u, bp, required in extra_page_jobs
            }
            for fut in concurrent.futures.as_completed(p2_futs):
                key, pg, u, required = p2_futs[fut]
                try:
                    cards, _ = fut.result()
                    pages_by_key[key][pg] = cards
                except Exception as exc:
                    if required:
                        raise
                    log(f"  [warn] GML tone page {u} skipped: {exc}")

        cards_by_key: dict[str, list[dict[str, str]]] = {}
        for k, _, _ in all_filter_jobs:
            ordered: list[dict[str, str]] = []
            for pg in sorted(pages_by_key[k]):
                ordered.extend(pages_by_key[k][pg])
            cards_by_key[k] = ordered

        tag_sets: dict[str, set[str]] = {}
        for k in filter_urls:
            tag_sets[k] = {merge_card_into_master(c) for c in cards_by_key[k]}

        tone_map: dict[str, str] = {}
        for idx_t, (_turl, tlabel) in enumerate(color_tones):
            for c in cards_by_key[f"tone:{idx_t}"]:
                hkey = merge_card_into_master(c)
                if hkey not in tone_map:
                    tone_map[hkey] = tlabel

    # Build item records
    items: list[dict[str, Any]] = []
    straight_wood_keys = {"sp:van-go-tan-bi-dlt", "sp:van-tan-bi-dlt", "sp:van-go-teak-dlt"}
    all_species_keys = [f"sp:{s}" for s, _ in species_slugs]
    species_label_by_key = {f"sp:{s}": lbl for s, lbl in species_slugs}

    for hkey, info in sorted(master.items()):
        sku = clean_text(info["title"])
        sku = re.sub(r"^Ml\s+", "ML ", sku)
        sku = re.sub(r"^CT-", "CT ", sku)

        # Surface & subline
        if hkey in tag_sets["surf_metallica"]:
            surface, subline = "laminate", "Metallica"
        elif hkey in tag_sets["surf_melamine"]:
            surface = "melamine"
            if hkey in tag_sets["sub_vso"]:
                subline = "V Số"
            elif hkey in tag_sets["sub_sgp"]:
                subline = "SGP"
            else:
                subline = "Melamine"
        elif hkey in tag_sets["surf_laminate"]:
            surface = "laminate"
            subline = "Ballad Laminates" if hkey in tag_sets["sub_ballad"] else "Cata Laminates"
        elif hkey in tag_sets["surf_acrylic"]:
            surface, subline = "acrylic", "Acrylic"
        else:
            # Fallback by SKU prefix
            up = sku.upper()
            if up.startswith("MT "):
                surface, subline = "laminate", "Metallica"
            elif up.startswith(("CT ", "BL ")):
                surface, subline = "laminate", "Cata Laminates"
            elif up.startswith(("A ", "P ")):
                surface, subline = "acrylic", "Acrylic"
            else:
                surface, subline = "melamine", "Melamine"

        species_name = ""
        has_species = False
        for spk in all_species_keys:
            if hkey in tag_sets[spk]:
                has_species = True
                if not species_name:
                    species_name = species_label_by_key[spk]

        # Pattern / group / finish (strict precedence per Spec Miner §3.3)
        # Check Metallica / kim-loai FIRST before gi-set-trang-tri-dlt!
        deferred = False
        if hkey in tag_sets["surf_metallica"] or hkey in tag_sets["pat_kimloai"]:
            pattern, group = "kl", "Vải, kim loại"
            finish = "gloss" if hkey in tag_sets["mt_bongguong"] else "metallic"
        elif hkey in tag_sets["pat_donsac"]:
            pattern, group = "", "Màu trơn"
            finish = "gloss" if (surface == "acrylic" or sku.upper().endswith(" HG")) else "matte"
        elif hkey in tag_sets["pat_vango"] or has_species:
            group = "Vân gỗ"
            pattern = "goth" if any(hkey in tag_sets[k] for k in straight_wood_keys) else "go"
            if surface == "acrylic":
                finish = "gloss"
            elif subline == "V Số":
                finish = "textured"
            else:
                finish = "matte"
        elif hkey in tag_sets["pat_vanvai"]:
            pattern, group, finish = "vai", "Vải, kim loại", "fabric"
        elif hkey in tag_sets["pat_vanda"]:
            pattern, group, finish = "da", "Đá, bê tông", "stone"
        elif hkey in tag_sets["pat_vanbeton"]:
            pattern, group, finish = "betong", "Đá, bê tông", "stone"
        elif hkey in tag_sets["pat_trangtri"]:
            if surface == "acrylic":
                if sku.upper() == "P 822 G":
                    pattern, group, finish = "vai", "Vải, kim loại", "gloss"
                else:
                    pattern, group, finish = "maicat", "Hiệu ứng khác", "gloss"
            elif surface == "laminate":
                pattern, group, finish = "vai", "Vải, kim loại", "fabric"
            else:
                pattern, group, finish = "maicat", "Hiệu ứng khác", "matte"
        elif (
            hkey in tag_sets["pat_trangtri_khac"]
            or hkey in tag_sets["pat_hoala"]
            or hkey in tag_sets["pat_decors"]
        ):
            pattern, group, finish = "maicat", "Hiệu ứng khác", "matte"
        else:
            # Known verified untagged Melamines + dynamic fallback for any future untagged SKU
            if sku.upper() == "ML 6887":
                pattern, group, finish = "goth", "Vân gỗ", "matte"
            elif sku.upper() == "ML 6878":
                pattern, group, finish = "go", "Vân gỗ", "matte"
            else:
                pattern, group, finish = "__DEFERRED__", "Hiệu ứng khác", "matte"
                deferred = True

        # Clean Vietnamese name synthesis (never parse noisy image filenames!)
        tone = tone_map.get(hkey, "")
        mt_sub = ""
        if hkey in tag_sets["mt_bongguong"]:
            mt_sub = "Bóng gương"
        elif hkey in tag_sets["mt_songnuoc"]:
            mt_sub = "Sóng nước"
        elif hkey in tag_sets["mt_vankimloai"]:
            mt_sub = "Vân xước"
        elif hkey in tag_sets["mt_giset"]:
            mt_sub = "Gỉ sét trang trí"

        name = _gml_synthesize_name(pattern, group, surface, subline, species_name, tone, mt_sub)

        items.append(
            {
                "id": f"gml-{SURF3[surface]}-{slugify_id(sku)}",
                "brand": "Minh Long",
                "surface": surface,
                "subline": subline,
                "sku": sku,
                "name": name,
                "group": group,
                "pattern": pattern,
                "finish": finish,
                "img_url": info["img"],
                "href": info["href"],
                "_gml_meta": {
                    "species": species_name,
                    "tone": tone,
                    "mt_sub": mt_sub,
                    "deferred": deferred,
                },
            }
        )

    log(f"Gỗ Minh Long total: {len(items)} SKUs")
    return items


def _gml_synthesize_name(
    pattern: str, group: str, surface: str, subline: str, species: str, tone: str, mt_sub: str
) -> str:
    if subline == "Metallica" or pattern == "kl":
        base = f"Metallica {mt_sub or 'Kim loại'}"
        return f"{base} {tone}".strip() if tone else base
    if group == "Vân gỗ":
        base = species or "Vân gỗ"
        if tone:
            base = f"{base} {tone}"
        if subline in ("V Số", "SGP", "Ballad Laminates"):
            base = f"{base} ({subline})"
        return base
    if pattern == "":
        base = f"Đơn sắc {tone}" if tone else f"{subline} đơn sắc"
        if surface == "acrylic":
            base += " bóng gương"
        elif subline in ("V Số", "SGP", "Ballad Laminates") and tone:
            base += f" ({subline})"
        return base
    pat_vi = {
        "vai": "Vân vải",
        "da": "Vân đá",
        "betong": "Vân bê tông",
    }.get(pattern, "Vân trang trí")
    return f"{pat_vi} {tone}".strip() if tone else pat_vi


# ---------------------------------------------------------------------------
# Brand 3: Mộc Phát (https://mocphat.com/)
# ---------------------------------------------------------------------------

class MocPhatParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.cards: list[dict[str, str]] = []
        self.max_page = 1
        self._in_card = False
        self._depth = 0
        self._cur: dict[str, str] = {}
        self._in_title_a = False
        self._title_buf: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        ad = {k.lower(): (v or "") for k, v in attrs}
        if tag == "a":
            href = ad.get("href", "").strip()
            m_pg = re.search(r"[?&]page=(\d+)", href)
            if m_pg:
                self.max_page = max(self.max_page, int(m_pg.group(1)))

        if not self._in_card:
            if tag == "div" and "group/item" in ad.get("class", "").split():
                self._in_card = True
                self._depth = 1
                self._cur = {"href": "", "img": "", "alt": "", "title": ""}
            return

        if tag == "div":
            self._depth += 1
        elif tag == "a":
            href = ad.get("href", "").strip()
            if href and not self._cur["href"]:
                self._cur["href"] = href
            if "line-clamp-2" in ad.get("class", "").split():
                self._in_title_a = True
                self._title_buf = []
        elif tag == "img" and not self._cur["img"]:
            src = (ad.get("data-src") or ad.get("src") or "").strip()
            if src:
                self._cur["img"] = src
            alt = clean_text(ad.get("alt", ""))
            if alt:
                self._cur["alt"] = alt

    def handle_data(self, data: str) -> None:
        if self._in_card and self._in_title_a:
            self._title_buf.append(data)

    def handle_endtag(self, tag: str) -> None:
        if not self._in_card:
            return
        if tag == "a" and self._in_title_a:
            self._cur["title"] = clean_text("".join(self._title_buf))
            self._in_title_a = False
            self._title_buf = []
        elif tag == "div":
            self._depth -= 1
            if self._depth <= 0:
                if self._cur.get("href"):
                    self.cards.append(self._cur)
                self._in_card = False
                self._cur = {}


MP_SPECIES_LABELS: list[tuple[str, str]] = [
    ("go-soi", "Gỗ Sồi"),
    ("go-oc-cho", "Gỗ Óc chó"),
    ("maple", "Tần Bì (Ash)"),
    ("maple-2", "Gỗ Thích (Maple)"),
    ("teak", "Gỗ Tếch"),
    ("van-go-du", "Gỗ Du"),
    ("pine", "Gỗ Thông"),
    ("van-anh-dao-cherry", "Gỗ Anh Đào"),
    ("van-go-bach-dan", "Gỗ Bạch Đàn"),
    ("van-go-chestnut", "Gỗ Hạt Dẻ"),
    ("van-go-dan-huong", "Gỗ Đàn Hương"),
    ("van-go-melamine-tao-applewood", "Gỗ Táo"),
    ("van-go-melamine-tokaj-lime", "Gỗ Tokaj Lime"),
    ("kitami-ruester-elegant", "Gỗ Kitami Ruester"),
]


MP_REQUIRED_CATS: set[str] = {
    "tat-ca-cac-mau",
    "van-go-2",
    "xu-huong-moi",
    "don-sac",
    "don-sac-2",
    "van-vai",
    "van-da",
    "kim-loai",
    "melamine-van-da",
    "sieu-khuyen-mai",
    "san-hang-giao-ngay",
}


def crawl_mocphat(client: HttpClient) -> list[dict[str, Any]]:
    log("Crawling Mộc Phát (full category union across Melamine, Laminate, Acrylic)...")
    surface_specs = [
        (
            "melamine",
            "melaminegiay-melamine",
            [
                "tat-ca-cac-mau",
                "van-go-2",
                "xu-huong-moi",
                "don-sac",
                "van-vai",
                "sieu-khuyen-mai",
                "van-da",
                "kim-loai",
                "melamine-van-da",
                "don-sac-2",
                "thang-xam",
                "don-sac-thang-nau",
                "egger",
                "premium-melamine",
                "go-soi",
                "go-oc-cho",
                "maple-2",
                "teak",
                "maple",
                "van-go-du",
                "van-go-melamine-tao-applewood",
                "van-go-melamine-tokaj-lime",
                "kitami-ruester-elegant",
                "van-go-bach-dan",
                "van-go-chestnut",
                "pine",
                "van-anh-dao-cherry",
                "van-go-dan-huong",
            ],
        ),
        (
            "laminate",
            "laminate-2",
            [
                "tat-ca-cac-mau",
                "xu-huong-moi",
                "van-go-2",
                "don-sac",
                "don-sac-2",
                "van-vai",
                "van-da",
                "kim-loai",
                "go-soi",
                "go-oc-cho",
                "van-go-chestnut",
                "van-go-du",
                "maple",
                "san-hang-giao-ngay",
            ],
        ),
        (
            "acrylic",
            "acrylic",
            [
                "xu-huong-moi",
                "tat-ca-cac-mau",
                "don-sac",
                "van-go-2",
            ],
        ),
    ]

    raw_by_surface: dict[str, dict[str, dict[str, Any]]] = {"melamine": {}, "laminate": {}, "acrylic": {}}

    def fetch_mp_page(url: str) -> tuple[list[dict[str, str]], int]:
        body, _ = client.get_text(url, polite_sleep=False)
        pp = MocPhatParser()
        pp.feed(body)
        return pp.cards, pp.max_page

    # Two-phase flat parallel fetch across all Mộc Phát categories (deadlock-free)
    all_cat_jobs: list[tuple[str, str, str]] = []
    for surface, base_slug, cats in surface_specs:
        for cat in cats:
            all_cat_jobs.append((surface, cat, f"https://mocphat.com/san-pham/{base_slug}/{cat}"))

    pages_by_job: dict[tuple[str, str], dict[int, list[dict[str, str]]]] = {
        (s, c): {} for s, c, _ in all_cat_jobs
    }
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as ex:
        p1_futs = {
            ex.submit(fetch_mp_page, url): (s, c, url, c in MP_REQUIRED_CATS)
            for s, c, url in all_cat_jobs
        }
        p2_jobs: list[tuple[str, str, int, str, bool]] = []
        for fut in concurrent.futures.as_completed(p1_futs):
            s, c, url, required = p1_futs[fut]
            try:
                cards, max_pg = fut.result()
                pages_by_job[(s, c)][1] = cards
                sep = "&" if "?" in url else "?"
                for pg in range(2, max_pg + 1):
                    p2_jobs.append((s, c, pg, f"{url}{sep}page={pg}", required))
            except Exception as exc:
                if required:
                    raise
                log(f"  [warn] Mộc Phát optional {s}/{c} failed: {exc}")

        if p2_jobs:
            p2_futs = {
                ex.submit(fetch_mp_page, url): (s, c, pg, url, required)
                for s, c, pg, url, required in p2_jobs
            }
            for fut in concurrent.futures.as_completed(p2_futs):
                s, c, pg, url, required = p2_futs[fut]
                try:
                    cards, _ = fut.result()
                    pages_by_job[(s, c)][pg] = cards
                except Exception as exc:
                    if required:
                        raise
                    log(f"  [warn] Mộc Phát optional page {url} failed: {exc}")

    cards_by_job: dict[tuple[str, str], list[dict[str, str]]] = {}
    for s, c, _ in all_cat_jobs:
        ordered: list[dict[str, str]] = []
        for pg in sorted(pages_by_job[(s, c)]):
            ordered.extend(pages_by_job[(s, c)][pg])
        cards_by_job[(s, c)] = ordered

    for surface, _base_slug, cats in surface_specs:
        bucket = raw_by_surface[surface]
        for cat in cats:
            for c in cards_by_job[(surface, cat)]:
                full_href = urljoin("https://mocphat.com/", c["href"])
                hkey = norm_url(full_href)
                img_url = urljoin("https://mocphat.com/", c["img"]) if c["img"] else ""
                title = c["title"] or c["alt"]
                entry = bucket.get(hkey)
                if entry is None:
                    entry = {
                        "href": full_href,
                        "title": title,
                        "img_url": img_url,
                        "cats": set(),
                    }
                    bucket[hkey] = entry
                else:
                    if not entry["img_url"] and img_url:
                        entry["img_url"] = img_url
                    if not entry["title"] and title:
                        entry["title"] = title
                entry["cats"].add(cat)
        log(f"  Mộc Phát {surface}: {len(bucket)} unique SKUs")

    # Classify & build items
    items: list[dict[str, Any]] = []
    # Map image URL -> classified info for cross-surface inheritance (e.g. Laminate 0354 <- Melamine 0354)
    classified_by_img: dict[str, dict[str, Any]] = {}

    for surface in ("melamine", "laminate", "acrylic"):
        for hkey, rec in sorted(raw_by_surface[surface].items()):
            img_u = rec["img_url"]
            if not img_u or img_u.rstrip("/").endswith("/uploads") or not re.search(r"\.(?:webp|jpe?g|png)(?:\?.*)?$", img_u, re.I):
                log(
                    f"  [warn] Skipping Mộc Phát {surface} {rec['title']!r}: "
                    f"vendor CMS has no swatch image ({img_u!r})"
                )
                continue
            cats: set[str] = rec["cats"]
            t = clean_text(rec["title"])
            # Sanitize vendor typos & casing quirks (Spec Miner §3.4)
            t = re.sub(r"^Lamninate\b", "Laminate", t, flags=re.I)
            t = re.sub(r"^Acryic\b", "Acrylic", t, flags=re.I)
            sku = re.sub(r"^(?:Melamine|Laminate|Acrylic)\s+", "", t, flags=re.I)
            sku = re.sub(r"(\d)LU\b", r"\1 LU", sku)
            sku = clean_text(sku)

            is_lu = ("melamine-van-da" in cats) or bool(re.search(r"\bLU\b", sku))
            if surface == "melamine":
                if "egger" in cats:
                    subline = "Egger Melamine"
                elif "premium-melamine" in cats:
                    subline = "Premium Melamine"
                elif is_lu:
                    subline = "Melamine LU"
                else:
                    subline = "Melamine"
            elif surface == "laminate":
                subline = "Laminate"
            else:
                subline = "Acrylic"

            # Pattern & Group (strict precedence: don-sac/don-sac-2/melamine-van-da BEFORE van-go-2!)
            is_mi80 = surface == "acrylic" and sku.upper() == "MI80"
            if is_mi80:
                pattern, group = "", "Vải, kim loại"
            elif cats & {"don-sac", "don-sac-2", "melamine-van-da"}:
                pattern, group = "", "Màu trơn"
            elif "kim-loai" in cats:
                pattern, group = "kl", "Vải, kim loại"
            elif "van-vai" in cats:
                pattern, group = "vai", "Vải, kim loại"
            elif "van-da" in cats:
                pattern, group = "da", "Đá, bê tông"
            elif "van-go-2" in cats:
                group = "Vân gỗ"
                pattern = "goth" if ("maple" in cats or "teak" in cats) else "go"
            else:
                pattern, group = "__DEFERRED__", "Màu trơn"

            item = {
                "id": f"mp-{SURF3[surface]}-{slugify_id(sku)}",
                "brand": "Mộc Phát",
                "surface": surface,
                "subline": subline,
                "sku": sku,
                "name": "",
                "group": group,
                "pattern": pattern,
                "finish": "",
                "img_url": rec["img_url"],
                "href": rec["href"],
                "_mp_cats": cats,
                "_mp_is_lu": is_lu,
                "_mp_is_mi80": is_mi80,
            }
            items.append(item)
            if pattern != "__DEFERRED__" and rec["img_url"] and rec["img_url"] not in classified_by_img:
                classified_by_img[rec["img_url"]] = {
                    "pattern": pattern,
                    "group": group,
                    "cats": set(cats),
                }

    # Pass 2: cross-surface identical image URL inheritance (fixes Laminate 0354 -> Ash goth, Laminate 102 -> solid)
    for it in items:
        if it["pattern"] == "__DEFERRED__" and it["img_url"] in classified_by_img:
            ref = classified_by_img[it["img_url"]]
            it["pattern"] = ref["pattern"]
            it["group"] = ref["group"]
            it["_mp_cats"] |= {c for c, _ in MP_SPECIES_LABELS if c in ref["cats"]}
            log(f"  Mộc Phát inherited pattern for {it['surface']} {it['sku']}: pattern={it['pattern']!r}, group={it['group']!r}")

    for it in items:
        _mp_finalize_finish_and_name(it)

    log(f"Mộc Phát total: {len(items)} SKUs")
    return items


def _mp_finalize_finish_and_name(it: dict[str, Any]) -> None:
    cats: set[str] = it["_mp_cats"]
    pattern = it["pattern"]
    group = it["group"]
    surface = it["surface"]
    subline = it["subline"]
    is_lu = it["_mp_is_lu"]
    is_mi80 = it["_mp_is_mi80"]

    if is_mi80 or "kim-loai" in cats or pattern == "kl":
        finish = "metallic"
    elif surface == "acrylic":
        finish = "gloss"
    elif is_lu:
        finish = "textured"
    elif pattern == "vai":
        finish = "fabric"
    elif pattern == "da":
        finish = "stone"
    else:
        finish = "matte"
    it["finish"] = finish

    # Clean Vietnamese name
    if is_mi80:
        it["name"] = "Acrylic tráng gương kim loại"
        return
    if group == "Vân gỗ":
        species = ""
        for slug, lbl in MP_SPECIES_LABELS:
            if slug in cats:
                species = lbl
                break
        if species:
            if subline not in ("Melamine", "Laminate", "Acrylic"):
                if species.endswith(")") and "(" in species:
                    it["name"] = f"{species[:-1]} · {subline})"
                else:
                    it["name"] = f"{species} ({subline})"
            else:
                it["name"] = species
        else:
            it["name"] = f"{subline} vân gỗ"
    elif pattern == "":
        if is_lu:
            it["name"] = "Đơn sắc hiệu ứng LU"
        elif "thang-xam" in cats:
            it["name"] = "Đơn sắc xám"
        elif "don-sac-thang-nau" in cats:
            it["name"] = "Đơn sắc nâu"
        elif surface == "acrylic":
            it["name"] = "Acrylic đơn sắc bóng gương"
        else:
            it["name"] = f"{subline} đơn sắc"
    elif pattern == "vai":
        it["name"] = f"{subline} vân vải"
    elif pattern == "da":
        it["name"] = f"{subline} vân đá"
    elif pattern == "kl":
        it["name"] = f"{subline} kim loại"
    else:
        it["name"] = f"{subline} {group.lower()}"


# ---------------------------------------------------------------------------
# Brand 4: Ba Thanh (https://bathanh.com.vn/)
# ---------------------------------------------------------------------------

def _bt_parse_map_page(html_text: str, surface: str) -> list[tuple[str, str, str]]:
    """
    Parses <div class="vc_tta-panel ..."> panels and extracts (section_heading, href, card_img_url).
    Ignores top jump-menu headings completely because panels live inside div.vc_tta-panel.
    """
    panels = re.split(r'<div\s+class="vc_tta-panel(?:\s+[^"]*)?"', html_text)[1:]
    out: list[tuple[str, str, str]] = []
    seen: set[str] = set()
    for panel in panels:
        hm = re.search(
            r'<h4[^>]*class="[^"]*vc_tta-panel-title[^"]*"[^>]*>.*?<span[^>]*class="[^"]*vc_tta-title-text[^"]*"[^>]*>(.*?)</span>',
            panel,
            re.S | re.I,
        )
        if not hm:
            continue
        heading = clean_text(hm.group(1)).upper()
        cards = re.findall(
            r'<div[^>]*class="[^"]*wpb_single_image[^"]*"[^>]*>.*?<a[^>]*href="([^"]+)"[^>]*>(.*?)</a>',
            panel,
            re.S | re.I,
        )
        for raw_href, inner_html in cards:
            href = raw_href.strip()
            if not href or "bathanh.com.vn" not in href.lower():
                continue
            key = norm_url(href)
            if key not in seen:
                seen.add(key)
                card_img_url = ""
                im = re.search(r"<img[^>]*>", inner_html, re.I)
                if im:
                    sm = re.search(r'\b(?:data-lazy-src|data-src|src)="([^"]+)"', im.group(0), re.I)
                    if sm:
                        card_img_url = urljoin("https://bathanh.com.vn/", sm.group(1).strip())
                out.append((heading, href, card_img_url))
    log(f"  Ba Thanh {surface} map page: {len(out)} card links across {len(panels)} panels")
    return out


def _bt_extract_media_ids(content_rendered: str, featured_media: int) -> list[int]:
    unesc = html.unescape(content_rendered or "")
    # Handles regular quotes, smart quotes (&#8221; / &#8243; / \u201c \u201d \u2033), or bare ints
    ids = [
        int(m)
        for m in re.findall(
            r'\[vc_single_image[^\]]*\bimage\s*=\s*["\'\u201c\u201d\u2033\u2018\u2019]?(\d+)',
            unesc,
        )
    ]
    if not ids:
        ids = [int(m) for m in re.findall(r"wp-image-(\d+)", unesc)]
    if not ids and featured_media > 0:
        ids = [featured_media]
    # Preserve order, deduplicate
    seen: set[int] = set()
    uniq: list[int] = []
    for mid in ids:
        if mid not in seen:
            seen.add(mid)
            uniq.append(mid)
    return uniq


def _bt_norm_code(s: str) -> str:
    return re.sub(r"[^a-z0-9]", "", strip_vi(s).lower())


def crawl_bathanh(client: HttpClient) -> list[dict[str, Any]]:
    log("Crawling Ba Thanh (map pages + WP REST pages + batched WP media)...")
    mel_html, _ = client.get_text("https://bathanh.com.vn/map-ma-melamine", polite_sleep=False)
    lam_html, _ = client.get_text("https://bathanh.com.vn/map-mau-laminate", polite_sleep=False)

    # Always keep Melamine entries BEFORE Laminate entries so clean Melamine media lookup is populated first.
    map_entries: list[tuple[str, str, str, str]] = []  # (surface, heading, href, card_img_url)
    for heading, href, card_img_url in _bt_parse_map_page(mel_html, "melamine"):
        map_entries.append(("melamine", heading, href, card_img_url))
    for heading, href, card_img_url in _bt_parse_map_page(lam_html, "laminate"):
        map_entries.append(("laminate", heading, href, card_img_url))

    # Fetch all WP pages via REST API
    p1_data, p1_meta = client.get_json("https://bathanh.com.vn/wp-json/wp/v2/pages?per_page=100&page=1")
    total_pages = int(p1_meta.get("x_wp_totalpages") or 1)
    wp_pages: list[dict[str, Any]] = list(p1_data)
    if total_pages > 1:
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as ex:
            futs = [
                ex.submit(
                    client.get_json,
                    f"https://bathanh.com.vn/wp-json/wp/v2/pages?per_page=100&page={pg}",
                )
                for pg in range(2, total_pages + 1)
            ]
            for fut in futs:
                page_list, _ = fut.result()
                wp_pages.extend(page_list)
    log(f"  Ba Thanh WP REST pages fetched: {len(wp_pages)} (total_pages={total_pages})")

    pages_by_link: dict[str, dict[str, Any]] = {}
    for p in wp_pages:
        link = norm_url(p.get("link", ""))
        if link:
            pages_by_link[link] = p

    # Collect all referenced media IDs
    entry_pages: list[tuple[str, str, str, str, dict[str, Any], list[int]]] = []
    all_media_ids: set[int] = set()
    missing_pages: list[str] = []
    for surface, heading, href, card_img_url in map_entries:
        p = pages_by_link.get(norm_url(href))
        if p is None:
            missing_pages.append(href)
            continue
        mids = _bt_extract_media_ids(
            p.get("content", {}).get("rendered", ""),
            int(p.get("featured_media") or 0),
        )
        all_media_ids.update(mids)
        entry_pages.append((surface, heading, href, card_img_url, p, mids))

    if missing_pages:
        raise RuntimeError(f"Ba Thanh missing {len(missing_pages)} WP pages: {missing_pages[:5]}")

    # Batch-fetch media metadata in chunks of 80 IDs
    sorted_mids = sorted(all_media_ids)
    chunks = [sorted_mids[i : i + 80] for i in range(0, len(sorted_mids), 80)]
    media_by_id: dict[int, dict[str, Any]] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as ex:
        futs = [
            ex.submit(
                client.get_json,
                "https://bathanh.com.vn/wp-json/wp/v2/media?per_page=100&include="
                + ",".join(str(x) for x in ch),
            )
            for ch in chunks
        ]
        for fut in futs:
            mlist, _ = fut.result()
            for m in mlist:
                media_by_id[int(m["id"])] = m
    log(f"  Ba Thanh WP REST media fetched: {len(media_by_id)} / {len(all_media_ids)}")

    bt_pat_vi = {"go": "vân gỗ", "da": "vân đá", "vai": "vân vải"}
    # Clean full-sheet WP media URL lookup built from Melamine SKUs (e.g. "bt117" -> BT 117 full-sheet URL)
    mel_clean_img_by_code: dict[str, str] = {}

    items: list[dict[str, Any]] = []
    for surface, heading, href, card_img_url, p, mids in entry_pages:
        # Parse title.rendered per Spec Miner §3.5
        t = clean_text(p.get("title", {}).get("rendered", ""))
        t = re.sub(r"^MELAMINE\s+BA\s+THANH\s*[–-]\s*", "", t, flags=re.I)
        t = re.sub(r"^LAMINATE\s*[–-]\s*", "", t, flags=re.I)
        t = re.sub(
            r"\s*[–-]\s*(?:WOOD\s+GRAINS?|SOLID\s+COLORS?|STONE|FABRIC)\s*$",
            "",
            t,
            flags=re.I,
        )
        t = re.sub(r"^WAY\s*[–-]\s*", "WAY ", t, flags=re.I)
        sku = clean_text(t)

        # Heading -> (pattern, group)
        if "VÂN GỖ" in heading:
            pattern, group = "go", "Vân gỗ"
        elif "ĐƠN SẮC" in heading:
            pattern, group = "", "Màu trơn"
        elif "VÂN ĐÁ" in heading:
            pattern, group = "da", "Đá, bê tông"
        elif "VÂN VẢI" in heading:
            pattern, group = "vai", "Vải, kim loại"
        else:
            raise RuntimeError(f"Unknown Ba Thanh section heading: {heading!r} ({href})")

        # Clean Vietnamese name synthesis (pattern-specific labels + alphanumeric solid code BT A150)
        if surface == "laminate":
            subline = "WAY Laminate"
            name = "WAY Laminate đơn sắc" if pattern == "" else f"WAY Laminate {bt_pat_vi[pattern]}"
        else:
            subline = "Melamine"
            if pattern == "":
                if re.match(r"^(?:SC|BT)\s+[A-Z]?\d", sku, flags=re.I):
                    name = "Melamine đơn sắc"
                elif re.match(r"^BT\s+", sku, flags=re.I):
                    color_part = sku[3:].strip()
                    name = title_case_vi(color_part)
                else:
                    # 6 bare Vietnamese named solids: HỒNG, VÀNG, XANH CHUỐI, XANH COBAN, XANH DƯƠNG, XÁM CHÌ
                    name = title_case_vi(sku)
                    sku = f"BT {sku}"
            else:
                name = f"Melamine {bt_pat_vi[pattern]}"

        # Finish
        if pattern == "":
            finish = "textured" if sku.upper().endswith("MW") else "matte"
        elif pattern == "da":
            finish = "stone"
        elif pattern == "vai":
            finish = "fabric"
        else:
            finish = "matte"

        # Select clean full-sheet swatch media
        cands: list[dict[str, Any]] = []
        for mid in mids:
            m = media_by_id.get(mid)
            if not m:
                continue
            src = (m.get("source_url") or "").strip()
            bname = os.path.basename(urlparse(src).path).lower()
            if "soon" in bname or "background" in bname:
                continue
            cands.append(m)

        if not cands:
            raise RuntimeError(f"Ba Thanh SKU {sku} ({href}) has no valid media candidates (mids={mids})")

        chosen = None
        for m in cands:
            md = m.get("media_details") or {}
            w = int(md.get("width") or 0)
            h = int(md.get("height") or 0)
            if w > 0 and h > 0:
                ar = w / h
                if (1.7 <= ar <= 2.3) or (0.43 <= ar <= 0.58):
                    chosen = m
                    break
        if chosen is None:
            chosen = cands[0]

        md = chosen.get("media_details") or {}
        sizes = md.get("sizes") or {}
        if isinstance(sizes, dict) and "large" in sizes and sizes["large"].get("source_url"):
            img_url = sizes["large"]["source_url"]
        elif isinstance(sizes, dict) and "medium_large" in sizes and sizes["medium_large"].get("source_url"):
            img_url = sizes["medium_large"]["source_url"]
        else:
            img_url = chosen.get("source_url", "")

        src_full = chosen.get("source_url", "")

        # Detect unupdated cloned BT-01 template pages on Ba Thanh WAY Laminate (11/33 SKUs: 5 fabrics + 6 solids)
        chosen_bname = os.path.basename(urlparse(src_full).path).lower()
        img_bname = os.path.basename(urlparse(img_url).path).lower()
        is_cloned_bt01 = surface == "laminate" and (
            3586 in mids
            or mids == [3586, 5322]
            or "bt-01" in chosen_bname
            or "bt-01" in img_bname
        )
        if is_cloned_bt01:
            if not card_img_url:
                raise RuntimeError(
                    f"Cloned BT-01 Ba Thanh WAY Laminate {sku} ({href}) has no map card_img_url!"
                )
            if pattern != "":
                # Match BT\d+ code from map card basename against clean Ba Thanh Melamine full-sheet media
                card_base = os.path.basename(urlparse(card_img_url).path)
                card_stem = re.sub(r"\.[^.]+$", "", card_base)
                card_stem = re.sub(r"-\d+x\d+$", "", card_stem)
                m_bt = re.match(r"^(bt)[-_ ]?(\d+[a-z]?)(?:[-_].*)?$", card_stem, flags=re.I)
                code_key = f"bt{m_bt.group(2).lower()}" if m_bt else _bt_norm_code(card_stem)
                matched_clean = mel_clean_img_by_code.get(code_key)
                if not matched_clean:
                    raise RuntimeError(
                        f"Cloned BT-01 patterned WAY Laminate {sku} ({href}) card {card_base!r} "
                        f"(key={code_key!r}) could not match any clean Ba Thanh Melamine media!"
                    )
                img_url = matched_clean
                src_full = matched_clean
                log(f"  Ba Thanh WAY Laminate {sku}: replaced cloned BT-01 with clean Melamine map ({code_key} -> {os.path.basename(urlparse(img_url).path)})")
            else:
                # Solid WAY Laminate (0 texture bytes): sample center-50% #HEX directly from map card swatch
                img_url = card_img_url
                src_full = card_img_url
                log(f"  Ba Thanh WAY Laminate solid {sku}: replaced cloned BT-01 with card swatch ({os.path.basename(urlparse(img_url).path)})")

        if not img_url:
            raise RuntimeError(f"Ba Thanh SKU {sku} ({href}) resolved empty img_url")

        # Build-time safeguard: patterned WAY Laminates must NEVER resolve to BT-01
        if surface == "laminate" and pattern != "" and (
            "bt-01" in os.path.basename(urlparse(img_url).path).lower()
            or "bt-01" in os.path.basename(urlparse(src_full).path).lower()
        ):
            raise RuntimeError(f"Patterned Ba Thanh WAY Laminate {sku} resolved to BT-01: {img_url}")

        # Loud watermark check on patterned Ba Thanh media
        if pattern != "" and ("tao-tem-mau-web" in img_url.lower() or "tao-tem-mau-web" in src_full.lower()):
            raise RuntimeError(
                f"WATERMARKED patterned Ba Thanh image detected on {sku}: {img_url} ({src_full})"
            )

        if surface == "melamine":
            norm_k = _bt_norm_code(sku)
            if norm_k and "tao-tem-mau-web" not in img_url.lower() and "tao-tem-mau-web" not in src_full.lower():
                mel_clean_img_by_code[norm_k] = img_url

        items.append(
            {
                "id": f"bt-{SURF3[surface]}-{slugify_id(sku)}",
                "brand": "Ba Thanh",
                "surface": surface,
                "subline": subline,
                "sku": sku,
                "name": name,
                "group": group,
                "pattern": pattern,
                "finish": finish,
                "img_url": img_url,
                "href": href,
            }
        )

    log(f"Ba Thanh total: {len(items)} SKUs")
    return items


# ---------------------------------------------------------------------------
# Featured 6 Reconciliation & Defaults
# ---------------------------------------------------------------------------

def apply_featured_and_defaults(items: list[dict[str, Any]]) -> None:
    """
    Reconciles the 6 featured reference SKUs in-place (zero duplicates) and assigns
    surface-appropriate board/edge/price/grain defaults to all remaining SKUs.
    """
    # Step 1: Default fields for all items
    for it in items:
        surf = it["surface"]
        pat = it["pattern"]
        it["price"] = 0
        it["edge_price"] = 0
        if surf == "laminate":
            it["board"], it["edge"] = "lam18", "lam"
        elif surf == "acrylic":
            it["board"], it["edge"] = "acr18", "acr"
        elif surf == "veneer":
            it["board"], it["edge"] = "ven18", "pvc1"
        else:
            it["board"], it["edge"] = "", ""

        if pat in ("go", "goth"):
            it["grain"] = True
        elif pat == "":
            it["grain"] = False
        else:
            it["grain"] = None

    # Step 2: Reconcile the 6 featured reference SKUs in-place
    def find_one(brand: str, surface: str, exact_skus: list[str], fallback_re: str) -> dict[str, Any]:
        for target_sku in exact_skus:
            for it in items:
                if it["brand"] == brand and it["surface"] == surface and it["sku"].upper() == target_sku.upper():
                    return it
        pat_re = re.compile(fallback_re, re.I)
        for it in items:
            if it["brand"] == brand and it["surface"] == surface and pat_re.search(it["sku"]):
                return it
        raise RuntimeError(f"Featured SKU missing from live crawl: {brand} {surface} {exact_skus}")

    def apply_featured(it: dict[str, Any], patch: dict[str, Any]) -> None:
        was_solid = it["pattern"] == ""
        it.update(patch)
        now_solid = it["pattern"] == ""
        assert was_solid == now_solid, (
            f"Featured SKU {it['id']} flipped across solid/patterned boundary after process_item() "
            f"(was_solid={was_solid}, now_solid={now_solid})"
        )

    f_388 = find_one("An Cường", "melamine", ["MS 388 EV"], r"\b388\b")
    apply_featured(
        f_388,
        {
            "id": "ac-388ev",
            "sku": "MS 388 EV",
            "name": "Sồi tự nhiên · Santana Oak",
            "subline": "Melamine",
            "group": "Vân gỗ",
            "pattern": "go",
            "finish": "matte",
            "board": "mdf17v",
            "edge": "pvc1",
            "price": 740_000,
            "edge_price": 3_000,
            "grain": True,
        },
    )

    f_440 = find_one("An Cường", "melamine", ["MS 440 RL", "MS 440 NWG"], r"^MS\s*440\b")
    apply_featured(
        f_440,
        {
            "id": "ac-440rl",
            "name": "Óc chó đậm · Lyon Walnut",
            "subline": "Melamine",
            "group": "Vân gỗ",
            "pattern": "go",
            "finish": "matte",
            "board": "mdf17v",
            "edge": "pvc1",
            "price": 760_000,
            "edge_price": 3_000,
            "grain": True,
        },
    )

    f_101 = find_one("An Cường", "melamine", ["MS 101 SH"], r"^MS\s*101\b")
    apply_featured(
        f_101,
        {
            "id": "ac-101sh",
            "sku": "MS 101 SH",
            "name": "Trắng sứ · White",
            "subline": "Melamine",
            "group": "Màu trơn",
            "pattern": "",
            "finish": "matte",
            "board": "mdf17t",
            "edge": "pvc1",
            "price": 640_000,
            "edge_price": 2_500,
            "grain": False,
        },
    )

    f_parc01 = find_one("An Cường", "acrylic", ["PARC 01"], r"^PARC\s*01\b")
    apply_featured(
        f_parc01,
        {
            "id": "ac-parc01",
            "sku": "PARC 01",
            "name": "Acrylic trắng bóng · White",
            "subline": "High Gloss Acrylic",
            "group": "Màu trơn",
            "pattern": "",
            "finish": "gloss",
            "board": "acr18",
            "edge": "acr",
            "price": 2_050_000,
            "edge_price": 9_500,
            "grain": False,
        },
    )

    f_lk4451 = find_one("An Cường", "laminate", ["LK 4451 A"], r"^LK\s*4451\b")
    apply_featured(
        f_lk4451,
        {
            "id": "ac-lk4451",
            "sku": "LK 4451 A",
            "name": "Laminate sồi sáng · Coburg Oak",
            "subline": "Laminate Kingdom",
            "group": "Vân gỗ",
            "pattern": "goth",
            "finish": "satin",
            "board": "lam18",
            "edge": "lam",
            "price": 1_380_000,
            "edge_price": 6_500,
            "grain": True,
        },
    )

    f_ml202 = find_one("Minh Long", "melamine", ["ML 202"], r"^ML\s*202\b")
    apply_featured(
        f_ml202,
        {
            "id": "ml-202sh",
            "sku": "ML 202",
            "name": "Ghi sáng (SGP)",
            "group": "Màu trơn",
            "pattern": "",
            "finish": "matte",
            "board": "mdf17t",
            "edge": "pvc1",
            "price": 610_000,
            "edge_price": 2_500,
            "grain": False,
        },
    )


# ---------------------------------------------------------------------------
# CIEDE2000 & 47-Entry Legacy Alias Builder
# ---------------------------------------------------------------------------

def hex_to_lab(hex_str: str) -> tuple[float, float, float]:
    r = int(hex_str[1:3], 16) / 255.0
    g = int(hex_str[3:5], 16) / 255.0
    b = int(hex_str[5:7], 16) / 255.0

    def lin(c: float) -> float:
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4

    rl, gl, bl = lin(r), lin(g), lin(b)
    # sRGB D65 -> CIE XYZ (scaled to Y_n = 1.0)
    x = rl * 0.4124564 + gl * 0.3575761 + bl * 0.1804375
    y = rl * 0.2126729 + gl * 0.7151522 + bl * 0.0721750
    z = rl * 0.0193339 + gl * 0.1191920 + bl * 0.9503041

    xn, yn, zn = 0.95047, 1.00000, 1.08883

    def f(t: float) -> float:
        return t ** (1.0 / 3.0) if t > 0.008856 else (7.787 * t + 16.0 / 116.0)

    fx, fy, fz = f(x / xn), f(y / yn), f(z / zn)
    L = 116.0 * fy - 16.0
    a = 500.0 * (fx - fy)
    bb = 200.0 * (fy - fz)
    return (L, a, bb)


def ciede2000(lab1: tuple[float, float, float], lab2: tuple[float, float, float]) -> float:
    """Exact CIEDE2000 perceptual color difference (pure Python math)."""
    L1, a1, b1 = lab1
    L2, a2, b2 = lab2

    C1 = math.hypot(a1, b1)
    C2 = math.hypot(a2, b2)
    C_bar = 0.5 * (C1 + C2)
    C_bar7 = C_bar ** 7
    G = 0.5 * (1.0 - math.sqrt(C_bar7 / (C_bar7 + 25.0 ** 7)))

    a1p = (1.0 + G) * a1
    a2p = (1.0 + G) * a2
    C1p = math.hypot(a1p, b1)
    C2p = math.hypot(a2p, b2)

    def hp_fn(ap: float, bp: float) -> float:
        if ap == 0.0 and bp == 0.0:
            return 0.0
        ang = math.degrees(math.atan2(bp, ap))
        return ang + 360.0 if ang < 0.0 else ang

    h1p = hp_fn(a1p, b1)
    h2p = hp_fn(a2p, b2)

    dLp = L2 - L1
    dCp = C2p - C1p

    if C1p * C2p == 0.0:
        dhp = 0.0
    else:
        diff = h2p - h1p
        if abs(diff) <= 180.0:
            dhp = diff
        elif diff > 180.0:
            dhp = diff - 360.0
        else:
            dhp = diff + 360.0

    dHp = 2.0 * math.sqrt(C1p * C2p) * math.sin(math.radians(dhp / 2.0))

    L_barp = 0.5 * (L1 + L2)
    C_barp = 0.5 * (C1p + C2p)
    if C1p * C2p == 0.0:
        h_barp = h1p + h2p
    else:
        if abs(h1p - h2p) <= 180.0:
            h_barp = 0.5 * (h1p + h2p)
        elif (h1p + h2p) < 360.0:
            h_barp = 0.5 * (h1p + h2p + 360.0)
        else:
            h_barp = 0.5 * (h1p + h2p - 360.0)

    T = (
        1.0
        - 0.17 * math.cos(math.radians(h_barp - 30.0))
        + 0.24 * math.cos(math.radians(2.0 * h_barp))
        + 0.32 * math.cos(math.radians(3.0 * h_barp + 6.0))
        - 0.20 * math.cos(math.radians(4.0 * h_barp - 63.0))
    )

    d_theta = 30.0 * math.exp(-(((h_barp - 275.0) / 25.0) ** 2))
    C_barp7 = C_barp ** 7
    R_C = 2.0 * math.sqrt(C_barp7 / (C_barp7 + 25.0 ** 7))
    L_term = (L_barp - 50.0) ** 2
    S_L = 1.0 + (0.015 * L_term) / math.sqrt(20.0 + L_term)
    S_C = 1.0 + 0.045 * C_barp
    S_H = 1.0 + 0.015 * C_barp * T
    R_T = -math.sin(math.radians(2.0 * d_theta)) * R_C

    tL = dLp / S_L
    tC = dCp / S_C
    tH = dHp / S_H
    return math.sqrt(tL * tL + tC * tC + tH * tH + R_T * tC * tH)


def build_legacy_aliases(
    colors: list[dict[str, Any]],
    luma_sd_by_id: dict[str, float] | None = None,
) -> dict[str, str]:
    by_id = {c["id"]: c for c in colors}
    lab_cache = {c["id"]: hex_to_lab(c["hex"]) for c in colors}
    search_blob = {
        c["id"]: strip_vi(f"{c['sku']} {c['name']} {c['subline']}").lower()
        for c in colors
    }

    pinned = {
        "soi": "ac-388ev",
        "oc-cho": "ac-440rl",
        "trang": "ac-101sh",
    }
    aliases: dict[str, str] = dict(pinned)
    used_ids: set[str] = set(pinned.values())
    used_tex: set[str] = {by_id[tid]["tex"] for tid in used_ids if by_id[tid]["tex"]}
    used_solid_hex: set[str] = {by_id[tid]["hex"] for tid in used_ids if not by_id[tid]["tex"]}

    pattern_tiers: dict[str, list[tuple[str, float]]] = {
        "": [("", 0.0)],
        "go": [("go", 0.0), ("goth", 1.0)],
        "goth": [("goth", 0.0), ("go", 1.5)],
        "da": [("da", 0.0), ("tra", 8.0), ("maicat", 10.0), ("betong", 12.0)],
        "tra": [("tra", 0.0), ("da", 3.0), ("betong", 10.0)],
        "maicat": [("maicat", 0.0), ("da", 6.0), ("betong", 10.0)],
        "betong": [("betong", 0.0), ("da", 10.0)],
        "vai": [("vai", 0.0), ("betong", 15.0)],
        "kl": [("kl", 0.0), ("betong", 15.0)],
    }

    brand_tie = {"An Cường": 0.0, "Minh Long": 0.5, "Mộc Phát": 0.7, "Ba Thanh": 0.9}

    kw_bonuses: dict[str, tuple[tuple[str, ...], float]] = {
        "da-travertine": (("travertine", "traver tine"), -8.0),
        "terrazzo": (("terrazzo",), -8.0),
        "da-marquina": (("marquina", "nero"), -6.0),
        "tan-bi": (("ash", "tan bi"), -3.0),
        "thong": (("pine", "thong"), -3.0),
        "teak": (("teak",), -3.0),
        "anh-dao": (("cherry", "anh dao"), -3.0),
        "oc-cho-dam": (("walnut", "oc cho"), -3.0),
        "soi-trang": (("oak", "soi"), -2.0),
        "soi-xam": (("oak", "soi"), -2.0),
        "soi-khoi": (("oak", "soi"), -2.0),
        "mun": (("ebony", "wenge", "mun"), -3.0),
        "vai-lanh": (("linen", "lanh"), -2.0),
        "nhom-xuoc": (("silver", "inox", "alu", "chrome", "steel", "titan", "nhom"), -2.0),
        "dong-xuoc": (("bronze", "copper", "brass", "gold", "champagne", "dong"), -3.0),
        "den-xuoc": (("black", "dark", "nero", "anthracite", "gunmetal", "den"), -2.0),
        "xanh-reu": (("olive", "moss", "mentha", "fern", "kombu", "reu"), -1.5),
        "xanh-bac": (("mint", "mentha", "sage", "aqua", "bac ha"), -1.5),
    }

    pattern_order = ["tra", "maicat", "betong", "da", "kl", "vai", "goth", "go", ""]
    pat_rank = {p: i for i, p in enumerate(pattern_order)}

    remaining = [entry for entry in LEGACY_47 if entry[0] not in pinned]
    remaining.sort(key=lambda e: (pat_rank[e[3]], e[0]))

    for lid, lname, lhex, lpat, _ in remaining:
        tier_map = dict(pattern_tiers[lpat])
        if lpat in {"tra", "maicat", "kl"}:
            surf_pen = {"melamine": 0.0, "laminate": 0.5, "veneer": 6.0, "acrylic": 10.0, "khac": 8.0}
        else:
            surf_pen = {"melamine": 0.0, "laminate": 4.0, "veneer": 6.0, "acrylic": 10.0, "khac": 8.0}

        llab = hex_to_lab(lhex)
        kw_spec = kw_bonuses.get(lid)

        best_key: tuple[float, str] | None = None
        best_c: dict[str, Any] | None = None

        for c in colors:
            cid = c["id"]
            if cid in used_ids:
                continue
            if c["price"] != 0 or c["edge_price"] != 0:
                continue
            cpat = c["pattern"]
            if cpat not in tier_map:
                continue
            if lpat == "":
                if cpat != "" or c["tex"] != "" or c["group"] != "Màu trơn":
                    continue
            else:
                if not c["tex"]:
                    continue

            de = ciede2000(llab, lab_cache[cid])
            score = de + tier_map[cpat] + surf_pen[c["surface"]] + brand_tie[c["brand"]]
            if kw_spec is not None:
                kws, bonus = kw_spec
                blob = search_blob[cid]
                if any(k in blob for k in kws):
                    score += bonus
            if c["tex"] and c["tex"] in used_tex:
                score += 30.0
            elif (not c["tex"]) and c["hex"] in used_solid_hex:
                score += 8.0
            if lpat != "" and luma_sd_by_id is not None and luma_sd_by_id.get(cid, 99.0) < 2.0:
                score += 20.0

            k = (round(score, 6), cid)
            if best_key is None or k < best_key:
                best_key = k
                best_c = c

        if best_c is None:
            raise RuntimeError(f"No eligible alias candidate found for legacy color {lid!r} ({lname}, {lpat})")

        aliases[lid] = best_c["id"]
        used_ids.add(best_c["id"])
        if best_c["tex"]:
            used_tex.add(best_c["tex"])
        else:
            used_solid_hex.add(best_c["hex"])

    # Strict assertions
    expected_keys = {e[0] for e in LEGACY_47}
    assert len(aliases) == 47 and set(aliases.keys()) == expected_keys
    assert all(tid in by_id for tid in aliases.values())
    assert len(set(aliases.values())) == 47, "Collision detected in legacy_aliases!"
    assert aliases["soi"] == "ac-388ev"
    assert aliases["oc-cho"] == "ac-440rl"
    assert aliases["trang"] == "ac-101sh"

    patterned_texs: list[str] = []
    log("--- 47-Entry Legacy Alias Audit ---")
    for lid, lname, lhex, lpat, _ in LEGACY_47:
        t = by_id[aliases[lid]]
        if lpat == "":
            assert t["pattern"] == "" and t["tex"] == "" and t["tex_aspect"] == 0, (
                f"Solid legacy {lid} mapped to textured {t['id']}"
            )
        else:
            assert t["tex"] != "", f"Patterned legacy {lid} mapped to untextured {t['id']}"
            patterned_texs.append(t["tex"])
        de = ciede2000(hex_to_lab(lhex), lab_cache[t["id"]])
        warn = " [WARN dE>20]" if de > 20.0 else ""
        log(
            f"  {lid:14s} ({lhex}, {lpat or 'solid':6s}) -> {t['id']:26s} "
            f"[{t['brand']} / {t['surface']} / {t['sku']} | {t['hex']} | pat={t['pattern'] or 'solid':6s}] dE={de:5.2f}{warn}"
        )
    assert len(set(patterned_texs)) == 27, (
        f"Expected 27 distinct texture hashes for 27 patterned legacy aliases, got {len(set(patterned_texs))}"
    )

    return dict(sorted(aliases.items()))


# ---------------------------------------------------------------------------
# CBTP v1 Packfile Builder & Verification
# ---------------------------------------------------------------------------

def build_cbtp_pack(pack_map: dict[bytes, bytes]) -> bytes:
    """Packs sorted {hash8: webp_bytes} into CBTP v1 binary format."""
    sorted_keys = sorted(pack_map.keys())
    n = len(sorted_keys)
    header = struct.pack("<4sII", b"CBTP", 1, n)
    offset = 12 + 16 * n
    index_parts: list[bytes] = []
    payload_parts: list[bytes] = []
    for h8 in sorted_keys:
        blob = pack_map[h8]
        length = len(blob)
        assert len(h8) == 8
        assert blob[:4] == b"RIFF" and blob[8:12] == b"WEBP"
        index_parts.append(h8 + struct.pack("<II", offset, length))
        payload_parts.append(blob)
        offset += length
    pack_bytes = header + b"".join(index_parts) + b"".join(payload_parts)
    assert len(pack_bytes) == offset
    return pack_bytes


def verify_outputs(pack_bytes: bytes, catalog: dict[str, Any]) -> None:
    """Strict pre-write validation of CBTP v1 packfile and catalog.json invariants."""
    assert len(pack_bytes) <= MAX_PACK_BYTES, f"Packfile exceeds 9.5 MiB: {len(pack_bytes)}"
    magic, ver, count = struct.unpack_from("<4sII", pack_bytes, 0)
    assert magic == b"CBTP" and ver == 1
    assert count == catalog["counts"]["unique_textures"]
    assert len(pack_bytes) == catalog["counts"]["pack_bytes"]

    pack_index: dict[str, tuple[int, int]] = {}
    prev_h8 = b""
    expected_off = 12 + 16 * count
    for i in range(count):
        base = 12 + 16 * i
        h8 = pack_bytes[base : base + 8]
        off, length = struct.unpack_from("<II", pack_bytes, base + 8)
        if i > 0:
            assert h8 > prev_h8, f"Unsorted hash8 at index {i}"
        prev_h8 = h8
        assert off == expected_off, f"Non-contiguous offset at {i}: {off} != {expected_off}"
        blob = pack_bytes[off : off + length]
        assert blob[:4] == b"RIFF" and blob[8:12] == b"WEBP", f"Invalid WebP magic at {i}"
        assert hashlib.sha256(blob).digest()[:8] == h8, f"SHA-256 mismatch at {i}"
        pack_index[h8.hex()] = (off, length)
        expected_off += length
    assert expected_off == len(pack_bytes)

    colors = catalog["colors"]
    assert catalog["counts"]["total"] == len(colors)
    assert [c["id"] for c in colors[:6]] == FEATURED_ORDER

    seen_ids: set[str] = set()
    by_brand: dict[str, int] = {}
    solids = 0
    patterned = 0
    used_tex_hashes: set[str] = set()

    for c in colors:
        cid = c["id"]
        assert cid not in seen_ids, f"Duplicate id: {cid}"
        seen_ids.add(cid)
        assert ID_RE.match(cid), f"Invalid id syntax: {cid!r}"
        assert 1 <= len(c["sku"]) <= 60, f"Invalid sku len: {c['sku']!r}"
        assert 1 <= len(c["name"]) <= 200, f"Invalid name len: {c['name']!r}"
        assert c["brand"] in VALID_BRANDS, f"Invalid brand: {c['brand']!r}"
        assert c["surface"] in VALID_SURFACES, f"Invalid surface: {c['surface']!r}"
        assert c["pattern"] in VALID_PATTERNS, f"Invalid pattern: {c['pattern']!r}"
        assert c["group"] in VALID_GROUPS, f"Invalid group: {c['group']!r}"
        assert c["finish"] in VALID_FINISHES, f"Invalid finish: {c['finish']!r}"
        assert HEX_RE.match(c["hex"]), f"Invalid hex: {c['hex']!r}"
        assert c["board"] in VALID_BOARDS, f"Invalid board: {c['board']!r}"
        assert c["edge"] in VALID_EDGES, f"Invalid edge: {c['edge']!r}"
        assert c["grain"] in (True, False, None), f"Invalid grain: {c['grain']!r}"

        by_brand[c["brand"]] = by_brand.get(c["brand"], 0) + 1
        if c["pattern"] == "":
            assert c["tex"] == "" and c["tex_aspect"] == 0, f"Solid has tex: {cid}"
            solids += 1
        else:
            assert HASH16_RE.match(c["tex"]), f"Invalid tex hash on {cid}: {c['tex']!r}"
            assert c["tex"] in pack_index, f"Missing tex in pack on {cid}: {c['tex']}"
            assert c["tex_aspect"] in (1, 2), f"Invalid tex_aspect on {cid}: {c['tex_aspect']}"
            used_tex_hashes.add(c["tex"])
            patterned += 1

    assert solids == catalog["counts"]["solids"]
    assert patterned == catalog["counts"]["patterned"]
    assert solids + patterned == len(colors)
    assert used_tex_hashes == set(pack_index.keys()), "Orphaned texture blob in textures.pack!"

    # Minimum brand floors (guard against silent partial crawls)
    assert by_brand.get("An Cường", 0) >= 1700, f"An Cường floor violated: {by_brand}"
    assert by_brand.get("Minh Long", 0) >= 600, f"Minh Long floor violated: {by_brand}"
    assert by_brand.get("Mộc Phát", 0) >= 500, f"Mộc Phát floor violated: {by_brand}"
    assert by_brand.get("Ba Thanh", 0) >= 250, f"Ba Thanh floor violated: {by_brand}"
    assert len(colors) >= 3000, f"Total SKU floor violated: {len(colors)}"

    # Legacy aliases integrity & decoded texture contrast check
    aliases = catalog["legacy_aliases"]
    assert len(aliases) == 47
    assert set(aliases.keys()) == {e[0] for e in LEGACY_47}
    assert all(v in seen_ids for v in aliases.values())
    assert len(set(aliases.values())) == 47

    by_id = {c["id"]: c for c in colors}
    for lid, _lname, _lhex, lpat, _ in LEGACY_47:
        target = by_id[aliases[lid]]
        if lpat != "":
            off, length = pack_index[target["tex"]]
            with Image.open(io.BytesIO(pack_bytes[off : off + length])) as im:
                dec_sd = float(ImageStat.Stat(im.convert("L")).stddev[0])
            assert dec_sd >= 2.0, (
                f"Patterned legacy alias {lid} -> {target['id']} has near-flat decoded WebP luma_sd={dec_sd:.2f} < 2.0"
            )

    # Patterned Ba Thanh WAY Laminates must never be flat/blank (e.g. cloned BT-01)
    for c in colors:
        if c["brand"] == "Ba Thanh" and c["surface"] == "laminate" and c["pattern"] != "":
            off, length = pack_index[c["tex"]]
            with Image.open(io.BytesIO(pack_bytes[off : off + length])) as im:
                dec_sd = float(ImageStat.Stat(im.convert("L")).stddev[0])
            assert dec_sd >= 1.0, (
                f"Patterned Ba Thanh WAY Laminate {c['id']} has flat decoded WebP luma_sd={dec_sd:.2f} < 1.0"
            )


# ---------------------------------------------------------------------------
# Main Pipeline
# ---------------------------------------------------------------------------

def run_pipeline(out_dir: str, cache_dir: str, timestamp: str) -> None:
    t0 = time.monotonic()
    client = HttpClient(cache_dir)

    # 1. Crawl all 4 official vendor catalogs in parallel (4 distinct domains)
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as brand_ex:
        f_ac = brand_ex.submit(crawl_ancuong, client)
        f_gml = brand_ex.submit(crawl_minhlong, client)
        f_mp = brand_ex.submit(crawl_mocphat, client)
        f_bt = brand_ex.submit(crawl_bathanh, client)
        ac_items = f_ac.result()
        gml_items = f_gml.result()
        mp_items = f_mp.result()
        bt_items = f_bt.result()

    all_items = ac_items + gml_items + mp_items + bt_items
    log(
        f"Total crawled SKUs: {len(all_items)} "
        f"(AC={len(ac_items)}, GML={len(gml_items)}, MP={len(mp_items)}, BT={len(bt_items)})"
    )

    for it in all_items:
        if not it["img_url"].startswith(("http://", "https://")):
            raise RuntimeError(
                f"Invalid/missing img_url on {it['brand']} {it['surface']} {it['sku']}: {it['img_url']!r}"
            )

    # 2. Download all unique swatch images concurrently, round-robin interleaved across domains
    by_host: dict[str, list[str]] = {}
    for u in sorted({it["img_url"] for it in all_items}):
        host = (urlparse(u).hostname or "").lower()
        by_host.setdefault(host, []).append(u)
    unique_urls: list[str] = []
    buckets = [by_host[h] for h in sorted(by_host)]
    max_len = max((len(b) for b in buckets), default=0)
    for i in range(max_len):
        for b in buckets:
            if i < len(b):
                unique_urls.append(b[i])

    log(f"Downloading {len(unique_urls)} unique swatch images across {len(buckets)} hosts...")
    dl_start = time.monotonic()
    raw_images: dict[str, bytes] = {}
    failures: list[tuple[str, str]] = []

    with concurrent.futures.ThreadPoolExecutor(max_workers=24) as ex:
        fut_to_url = {ex.submit(client.get_image, u): u for u in unique_urls}
        done_count = 0
        for fut in concurrent.futures.as_completed(fut_to_url):
            u = fut_to_url[fut]
            try:
                raw_images[u] = fut.result()
            except Exception as exc:
                failures.append((u, str(exc)))
            done_count += 1
            if done_count % 500 == 0 or done_count == len(unique_urls):
                log(f"  Downloaded {done_count}/{len(unique_urls)} images ({time.monotonic() - dl_start:.1f}s)")

    if failures:
        for u, err in failures[:10]:
            log(f"  [ERROR] Image download failed: {u} -> {err}")
        raise RuntimeError(f"{len(failures)} image downloads failed; aborting.")

    # 3. Decode, sample center-50% #HEX & luma_sd, resolve deferred classifications,
    #    trim white borders, align orientation & build Stage-1 deduplicated canonical images.
    log("Analyzing swatch images (center-50% median #HEX, border trim, C-Sobel orientation, Stage-1 dedup)...")
    proc_start = time.monotonic()
    trimmed_count = 0
    rotated_count = 0

    # Stage-1 canonical map: canon_key -> (PIL RGB Image, is_low_contrast)
    canon_images: dict[tuple[bytes, tuple[int, int], bool], tuple[Image.Image, bool]] = {}
    item_canon_key: dict[int, tuple[bytes, tuple[int, int], bool]] = {}

    def process_item(idx: int) -> tuple[int, str, float, bool, int, tuple[bytes, tuple[int, int], bool] | None, Image.Image | None, bool, bool]:
        it = all_items[idx]
        raw = raw_images[it["img_url"]]
        rgb = decode_rgb(raw)
        hex_str, luma_sd, med_luma = sample_color_stats(rgb)

        # Resolve any deferred uncategorized item (e.g. Mộc Phát Melamine 0613/0651, Laminate 102, GML untagged)
        pat = it["pattern"]
        if pat == "__DEFERRED__":
            if it["brand"] == "Mộc Phát":
                if luma_sd < 1.5:
                    it["pattern"], it["group"] = "", "Màu trơn"
                else:
                    it["pattern"], it["group"] = "go", "Vân gỗ"
                _mp_finalize_finish_and_name(it)
            elif it["brand"] == "Minh Long":
                if luma_sd < 1.5:
                    it["pattern"], it["group"] = "", "Màu trơn"
                else:
                    gr = gradient_ratio(rgb, max_side=256)
                    if gr > 1.3 or gr < 0.77:
                        it["pattern"], it["group"] = "go", "Vân gỗ"
                    else:
                        it["pattern"], it["group"] = "maicat", "Hiệu ứng khác"
                meta = it["_gml_meta"]
                it["name"] = _gml_synthesize_name(
                    it["pattern"], it["group"], it["surface"], it["subline"],
                    meta["species"], meta["tone"], meta["mt_sub"]
                )
            pat = it["pattern"]

        if pat == "":
            return idx, hex_str, luma_sd, False, 0, None, None, False, False

        if it["brand"] == "Ba Thanh" and it["surface"] == "laminate" and luma_sd < 1.0:
            raise RuntimeError(
                f"Patterned Ba Thanh WAY Laminate {it['sku']} ({it['img_url']}) has near-flat luma_sd={luma_sd:.2f} < 1.0!"
            )

        rgb, was_trimmed = trim_white_borders(rgb, med_luma)
        norm_im, tex_aspect, gr = normalize_patterned_image(rgb, pat)
        sq_thr = 0.85 if pat in WOOD_PATTERNS else 0.80
        was_rotated = (rgb.width > rgb.height and tex_aspect == 2) or (
            pat in DIRECTIONAL_SQUARE_PATTERNS and gr < sq_thr
        )
        is_low = luma_sd < 5.0
        ckey = (hashlib.sha256(norm_im.tobytes()).digest(), norm_im.size, is_low)
        return idx, hex_str, luma_sd, is_low, tex_aspect, ckey, norm_im, was_trimmed, was_rotated

    # Running process_item across threads speeds up decode+Sobel+LANCZOS by ~3-4x!
    workers = min(8, os.cpu_count() or 4)
    item_raw_luma_sd: dict[int, float] = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as ex:
        for (
            idx,
            hex_str,
            luma_sd,
            is_low,
            tex_aspect,
            ckey,
            norm_im,
            was_trimmed,
            was_rotated,
        ) in ex.map(process_item, range(len(all_items))):
            it = all_items[idx]
            it["hex"] = hex_str
            it["tex_aspect"] = tex_aspect
            item_raw_luma_sd[idx] = luma_sd
            if was_trimmed:
                trimmed_count += 1
            if was_rotated:
                rotated_count += 1
            if ckey is not None and norm_im is not None:
                item_canon_key[idx] = ckey
                if ckey not in canon_images:
                    canon_images[ckey] = (norm_im, is_low)
            else:
                it["tex"] = ""

    # Free raw downloaded bytes now that all canonical RGB images are prepared
    raw_images.clear()
    log(
        f"Image analysis complete in {time.monotonic() - proc_start:.1f}s: "
        f"{len(canon_images)} unique Stage-1 canonical patterned images "
        f"(trimmed={trimmed_count}, rotated={rotated_count})"
    )

    # Apply featured 6 overrides and surface board/edge/grain defaults now that all deferred patterns are resolved
    apply_featured_and_defaults(all_items)

    # 4. Multithreaded libwebp encoding with automatic quality step-down ladder <= 9.5 MiB
    canon_list = list(canon_images.items())
    chosen_pack_bytes: bytes | None = None
    chosen_rung: tuple[int, int] | None = None
    chosen_hash16_by_ckey: dict[tuple[bytes, tuple[int, int], bool], str] = {}
    chosen_unique_count = 0

    for q_std, q_low in QUALITY_LADDER:
        enc_start = time.monotonic()

        def encode_one(
            entry: tuple[tuple[bytes, tuple[int, int], bool], tuple[Image.Image, bool]]
        ) -> tuple[tuple[bytes, tuple[int, int], bool], bytes, bytes]:
            ck, (im, is_low_c) = entry
            q = q_low if is_low_c else q_std
            buf = io.BytesIO()
            # Never pass exif= so all EXIF tags are stripped cleanly
            im.save(buf, format="WEBP", quality=q, method=6)
            webp = buf.getvalue()
            if webp[:4] != b"RIFF" or webp[8:12] != b"WEBP":
                raise RuntimeError("Invalid WebP output produced by Pillow")
            h8 = hashlib.sha256(webp).digest()[:8]
            return ck, h8, webp

        pack_map: dict[bytes, bytes] = {}
        hash16_by_ckey: dict[tuple[bytes, tuple[int, int], bool], str] = {}
        with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as ex:
            for ck, h8, webp in ex.map(encode_one, canon_list):
                if h8 in pack_map:
                    if pack_map[h8] != webp:
                        raise RuntimeError(f"SHA-256 8-byte collision on {h8.hex()}!")
                else:
                    pack_map[h8] = webp
                hash16_by_ckey[ck] = h8.hex()

        pack_bytes = build_cbtp_pack(pack_map)
        mib = len(pack_bytes) / (1024 * 1024)
        log(
            f"WebP rung q=({q_std}, {q_low}): {len(pack_map)} unique blobs, "
            f"{len(pack_bytes):,} bytes ({mib:.2f} MiB) in {time.monotonic() - enc_start:.1f}s"
        )
        if len(pack_bytes) <= MAX_PACK_BYTES:
            chosen_pack_bytes = pack_bytes
            chosen_rung = (q_std, q_low)
            chosen_hash16_by_ckey = hash16_by_ckey
            chosen_unique_count = len(pack_map)
            break

    if chosen_pack_bytes is None or chosen_rung is None:
        raise RuntimeError(
            f"All quality rungs {QUALITY_LADDER} exceeded MAX_PACK_BYTES ({MAX_PACK_BYTES:,} B)!"
        )

    # Free PIL images after encoding succeeds
    canon_images.clear()
    canon_list.clear()

    # Compute post-WebP decoded luma_sd per unique blob so legacy alias selection matches verify_outputs()
    chosen_webp_sd: dict[str, float] = {}
    _, _, pack_cnt = struct.unpack_from("<4sII", chosen_pack_bytes, 0)
    for i in range(pack_cnt):
        base = 12 + 16 * i
        h16 = chosen_pack_bytes[base : base + 8].hex()
        off, length = struct.unpack_from("<II", chosen_pack_bytes, base + 8)
        with Image.open(io.BytesIO(chosen_pack_bytes[off : off + length])) as im:
            chosen_webp_sd[h16] = float(ImageStat.Stat(im.convert("L")).stddev[0])

    # Assign final `tex` hash16 to every patterned SKU and build luma_sd lookup for alias builder
    luma_sd_by_id: dict[str, float] = {}
    for idx, it in enumerate(all_items):
        raw_sd = item_raw_luma_sd[idx]
        if it["pattern"] == "":
            it["tex"] = ""
            it["tex_aspect"] = 0
            luma_sd_by_id[it["id"]] = raw_sd
        else:
            h16 = chosen_hash16_by_ckey[item_canon_key[idx]]
            it["tex"] = h16
            luma_sd_by_id[it["id"]] = min(raw_sd, chosen_webp_sd[h16])

    # 5. Strip internal scratch keys & sort deterministically (Featured 6 hoisted to 0..6)
    featured_map = {fid: i for i, fid in enumerate(FEATURED_ORDER)}
    featured_items: list[dict[str, Any]] = []
    other_items: list[dict[str, Any]] = []

    for it in all_items:
        clean_row = {
            "id": it["id"],
            "sku": it["sku"],
            "name": it["name"],
            "brand": it["brand"],
            "surface": it["surface"],
            "subline": it["subline"],
            "group": it["group"],
            "hex": it["hex"],
            "pattern": it["pattern"],
            "finish": it["finish"],
            "tex": it["tex"],
            "tex_aspect": it["tex_aspect"],
            "board": it["board"],
            "edge": it["edge"],
            "price": it["price"],
            "edge_price": it["edge_price"],
            "grain": it["grain"],
        }
        if clean_row["id"] in featured_map:
            featured_items.append(clean_row)
        else:
            other_items.append(clean_row)

    featured_items.sort(key=lambda r: featured_map[r["id"]])
    other_items.sort(
        key=lambda r: (
            BRAND_ORDER[r["brand"]],
            SURFACE_ORDER[r["surface"]],
            natural_sort_key(r["sku"]),
            r["id"],
        )
    )
    final_colors = featured_items + other_items

    # 6. Build 47-entry CIEDE2000 scarcity-first legacy_aliases (penalizing near-flat patterned swatches)
    legacy_aliases = build_legacy_aliases(final_colors, luma_sd_by_id=luma_sd_by_id)

    solids_count = sum(1 for c in final_colors if c["pattern"] == "")
    patterned_count = len(final_colors) - solids_count

    catalog_payload = {
        "version": 1,
        "generated_at": timestamp,
        "counts": {
            "total": len(final_colors),
            "solids": solids_count,
            "patterned": patterned_count,
            "unique_textures": chosen_unique_count,
            "pack_bytes": len(chosen_pack_bytes),
        },
        "legacy_aliases": legacy_aliases,
        "colors": final_colors,
    }

    # 7. Strict pre-write self-validation
    verify_outputs(chosen_pack_bytes, catalog_payload)

    # 8. Atomic writes to baogia/static/textures.pack and baogia/static/catalog.json
    os.makedirs(out_dir, exist_ok=True)
    pack_path = os.path.join(out_dir, "textures.pack")
    json_path = os.path.join(out_dir, "catalog.json")
    pack_tmp = pack_path + ".tmp"
    json_tmp = json_path + ".tmp"

    json_bytes = (json.dumps(catalog_payload, ensure_ascii=False, indent=2) + "\n").encode("utf-8")
    try:
        with open(pack_tmp, "wb") as f:
            f.write(chosen_pack_bytes)
        with open(json_tmp, "wb") as f:
            f.write(json_bytes)
        os.replace(pack_tmp, pack_path)
        os.replace(json_tmp, json_path)
    except Exception:
        for p in (pack_tmp, json_tmp):
            if os.path.exists(p):
                os.remove(p)
        raise

    elapsed = time.monotonic() - t0
    log(
        f"SUCCESS in {elapsed:.1f}s | rung={chosen_rung} | "
        f"total={len(final_colors)} (solids={solids_count}, patterned={patterned_count}) | "
        f"unique_tex={chosen_unique_count} | "
        f"textures.pack={len(chosen_pack_bytes):,} B ({len(chosen_pack_bytes)/(1024*1024):.2f} MiB) | "
        f"catalog.json={len(json_bytes):,} B"
    )


def main() -> int:
    script_dir = os.path.dirname(os.path.abspath(__file__))
    default_out = os.path.abspath(os.path.join(script_dir, "..", "static"))

    ap = argparse.ArgumentParser(description="Build CabiPro 4-brand catalog.json and textures.pack")
    ap.add_argument("--out-dir", default=default_out, help="Output directory (default: baogia/static)")
    ap.add_argument("--cache-dir", default=None, help="Optional persistent cache directory for developer re-runs")
    ap.add_argument(
        "--timestamp",
        default=None,
        help="Optional ISO-8601 UTC timestamp for generated_at (default: current UTC time)",
    )
    args = ap.parse_args()

    ts = args.timestamp or datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    owned_tmp = args.cache_dir is None
    if owned_tmp:
        cache_dir = tempfile.mkdtemp(prefix="cabipro_catalog_")
        os.chmod(cache_dir, 0o700)
    else:
        cache_dir = os.path.abspath(args.cache_dir)
        os.makedirs(cache_dir, exist_ok=True)

    try:
        run_pipeline(os.path.abspath(args.out_dir), cache_dir, ts)
    finally:
        if owned_tmp:
            shutil.rmtree(cache_dir, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
