#!/usr/bin/env python3
"""Deterministic brand SVG, icon PNG, social preview PNG, and real-output money-shot GIF generator for blindgate."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
VERSION = "0.23.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b101b",
        "bg1": "#0f172a",
        "bg2": "#0b1120",
        "surface": "#151f32",
        "surface2": "#131c2e",
        "frame": "#243247",
        "stroke": "#334155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#38bdf8",
        "accent2": "#818cf8",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
        "green_bg": "#0c291a",
        "green_ink": "#86efac",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "amber_bg": "#2a2009",
        "amber_ink": "#fde68a",
    },
    "light": {
        "bg0": "#f8fafc",
        "bg1": "#f1f5f9",
        "bg2": "#e2e8f0",
        "surface": "#ffffff",
        "surface2": "#f1f5f9",
        "frame": "#cbd5e1",
        "stroke": "#cbd5e1",
        "title": "#0f172a",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#64748b",
        "accent": "#0284c7",
        "accent2": "#4f46e5",
        "blue_bg": "#e0f2fe",
        "blue_ink": "#0369a1",
        "green_bg": "#dcfce7",
        "green_ink": "#15803d",
        "red_bg": "#fee2e2",
        "red_ink": "#b91c1c",
        "amber_bg": "#fef3c7",
        "amber_ink": "#b45309",
    },
}

FONT_SANS = "'Inter', system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
FONT_MONO = "'JetBrains Mono', 'SFMono-Regular', ui-monospace, Menlo, Consolas, monospace"


def render_icon_svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512" role="img" aria-label="blindgate icon">
  <title>blindgate icon</title>
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#0f172a"/>
      <stop offset="100%" stop-color="#090d16"/>
    </linearGradient>
    <radialGradient id="glow" cx="50%" cy="46%" r="52%">
      <stop offset="0%" stop-color="#38bdf8" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#38bdf8" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#bg)" stroke="#243247" stroke-width="6"/>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#glow)"/>
  <path d="M92 256 Q256 122 420 256 Q256 390 92 256 Z" fill="#0d2538" fill-opacity="0.45" stroke="#f8fafc" stroke-width="20" stroke-linejoin="round"/>
  <line x1="92" y1="154" x2="92" y2="358" stroke="#38bdf8" stroke-width="14" stroke-linecap="round" opacity="0.65"/>
  <line x1="420" y1="154" x2="420" y2="358" stroke="#38bdf8" stroke-width="14" stroke-linecap="round" opacity="0.65"/>
  <circle cx="256" cy="256" r="64" fill="#38bdf8"/>
  <circle cx="256" cy="256" r="30" fill="#0b101b"/>
  <circle cx="274" cy="236" r="14" fill="#f8fafc"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 388 62" width="388" height="62" role="img" aria-label="blindgate Gate Truth {VERSION_TAG}">
  <title>blindgate {VERSION_TAG} - Gate Truth verification tool</title>
  <g transform="translate(2, 1)">
    <rect x="6" y="8" width="44" height="44" rx="11" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="2.6"/>
    <path d="M13 30 Q28 16 43 30 Q28 44 13 30 Z" fill="none" stroke="{p['title']}" stroke-width="2.8" stroke-linejoin="round"/>
    <circle cx="28" cy="30" r="6" fill="{p['accent']}"/>
    <circle cx="30" cy="28" r="2" fill="{p['title']}"/>
  </g>
  <text x="64" y="40" fill="{p['title']}" font-family="{FONT_SANS}" font-size="31" font-weight="750" letter-spacing="-0.8">blindgate</text>
  <rect x="210" y="18" width="100" height="25" rx="12.5" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <circle cx="225" cy="30.5" r="4" fill="{p['accent']}"/>
  <text x="235" y="34.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700" letter-spacing="0.6">GATE TRUTH</text>
  <rect x="318" y="18" width="64" height="25" rx="12.5" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="350" y="34.5" text-anchor="middle" fill="{p['blue_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{VERSION_TAG}</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 390" width="960" height="390" role="img" aria-label="blindgate syscall trace to verdict overview">
  <title>blindgate {VERSION_TAG} syscall trace to surface verdict pipeline</title>
  <defs>
    <pattern id="grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['stroke']}" opacity="0.45"/>
    </pattern>
  </defs>
  <rect width="960" height="390" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect width="960" height="390" rx="20" fill="url(#grid-{mode})"/>
  <text x="30" y="40" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">SYSCALL COVERAGE PROOF  /  BLINDGATE {VERSION_TAG}</text>
  <text x="30" y="70" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">Exit 0 is not proof. <tspan fill="{p['muted']}" font-size="15.5" font-weight="450">Diff real kernel file opens against every gate's claimed surface.</tspan></text>

  <rect x="28" y="96" width="318" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="46" y="122" fill="{p['blue_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">01  LINUX STRACE -F LOG</text>
  <line x1="46" y1="134" x2="328" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="158" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10.5">101 openat(AT_FDCWD, "src/app.py",</text>
  <text x="46" y="175" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="10.5">      O_RDONLY|O_CLOEXEC) = 3</text>
  <text x="46" y="201" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10.5">101 openat(AT_FDCWD, "docs/guide.md",</text>
  <text x="46" y="218" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="10.5">      O_RDONLY) = 4  [symlink]</text>
  <text x="46" y="244" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">101 openat(AT_FDCWD, "docs",</text>
  <text x="46" y="261" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">      O_RDONLY|O_DIRECTORY) = 5</text>
  <text x="46" y="287" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">101 openat(AT_FDCWD, "/etc/ld.so",</text>
  <text x="46" y="304" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">      O_RDONLY) = -1 ENOENT</text>

  <path d="M352 212 H368 M363 207 L368 212 L363 217" stroke="{p['accent']}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="374" y="96" width="232" height="232" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.8"/>
  <text x="392" y="122" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">02  BLINDGATE ENGINE</text>
  <line x1="392" y1="134" x2="588" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <rect x="392" y="148" width="196" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="404" y="170" fill="{p['head']}" font-family="{FONT_MONO}" font-size="11">Per-PID CWD &amp; FD Table</text>
  <rect x="392" y="194" width="196" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="404" y="216" fill="{p['head']}" font-family="{FONT_MONO}" font-size="11">openat2 Resolve Rules</text>
  <rect x="392" y="240" width="196" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="404" y="262" fill="{p['head']}" font-family="{FONT_MONO}" font-size="11">Canonical --root Scope</text>
  <rect x="392" y="286" width="196" height="28" rx="8" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="490" y="304" text-anchor="middle" fill="{p['blue_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">~55k syscalls/sec (Rust)</text>

  <path d="M612 212 H628 M623 207 L628 212 L623 217" stroke="{p['accent']}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="634" y="96" width="298" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="652" y="122" fill="{p['blue_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">03  DETERMINISTIC VERDICT</text>
  <line x1="652" y1="134" x2="914" y2="134" stroke="{p['stroke']}" stroke-width="1"/>

  <rect x="652" y="148" width="262" height="44" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="664" y="166" fill="{p['title']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">unit-tests</text>
  <text x="902" y="166" text-anchor="end" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">PROVEN (3)</text>
  <text x="664" y="183" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">surface: src/**, tests/**</text>

  <rect x="652" y="202" width="262" height="44" rx="9" fill="{p['red_bg']}" stroke="{p['red_ink']}" stroke-width="1.2"/>
  <text x="664" y="220" fill="{p['title']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">docs-check</text>
  <text x="902" y="220" text-anchor="end" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">UNPROVEN (0)</text>
  <text x="664" y="237" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">outside_reads: /etc/passwd</text>

  <rect x="652" y="256" width="262" height="56" rx="9" fill="{p['amber_bg']}" stroke="{p['amber_ink']}" stroke-width="1.2"/>
  <text x="664" y="278" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">--check -&gt; EXIT 1</text>
  <text x="664" y="298" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10">--evidence -&gt; blindgate-evidence/1</text>

  <rect x="28" y="342" width="904" height="32" rx="9" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="362" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11">Zero-dep Rust  |  Linux, macOS, Windows + Browser WASM Playground  |  Reusable GitHub Action</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 408" width="960" height="408" role="img" aria-label="How blindgate works">
  <title>How blindgate works from input ingestion to deterministic verification verdict</title>
  <rect width="960" height="408" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="30" y="42" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">ARCHITECTURE PIPELINE  /  BLINDGATE</text>
  <text x="30" y="72" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">What did the gate actually read?  <tspan fill="{p['muted']}" font-size="15.5" font-weight="450">Syscall-level read-set reconstruction across forks, descriptors, symlinks, and exec boundaries.</tspan></text>

  <rect x="28" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="46" y="122" width="42" height="26" rx="8" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="67" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">01</text>
  <text x="46" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">STRACE CAPTURE</text>
  <line x1="46" y1="190" x2="224" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="46" dy="0">Ingests offline strace -f</tspan><tspan x="46" dy="19">logs or runs a live</tspan><tspan x="46" dy="19">command under strace on</tspan><tspan x="46" dy="19">Linux</tspan></text>
  <path d="M245 218 H255 M251 214 L255 218 L251 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="258" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="276" y="122" width="42" height="26" rx="8" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="297" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">02</text>
  <text x="276" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">PROCESS FD TABLE</text>
  <line x1="276" y1="190" x2="454" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="276" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="276" dy="0">Tracks per-PID cwd, openat</tspan><tspan x="276" dy="19">dirfds, dup/fcntl flags,</tspan><tspan x="276" dy="19">clone shares, split lines,</tspan><tspan x="276" dy="19">and O_CLOEXEC</tspan></text>
  <path d="M475 218 H485 M481 214 L485 218 L481 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="488" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="506" y="122" width="42" height="26" rx="8" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="527" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">03</text>
  <text x="506" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">CANONICAL SCOPING</text>
  <line x1="506" y1="190" x2="684" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="506" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="506" dy="0">Models openat2 resolve</tspan><tspan x="506" dy="19">bounds, scopes --root,</tspan><tspan x="506" dy="19">and isolates symlink</tspan><tspan x="506" dy="19">escapes to outside_reads</tspan></text>
  <path d="M705 218 H715 M711 214 L715 218 L711 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="718" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="736" y="122" width="42" height="26" rx="8" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="757" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">04</text>
  <text x="736" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">SURFACE VERDICT</text>
  <line x1="736" y1="190" x2="914" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="736" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="736" dy="0">Matches read_set against</tspan><tspan x="736" dy="19">claimed globs, gates</tspan><tspan x="736" dy="19">--check, and emits</tspan><tspan x="736" dy="19">blindgate-evidence/1</tspan></text>

  <rect x="28" y="350" width="904" height="38" rx="10" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <circle cx="48" cy="369" r="4.5" fill="{p['green_ink']}"/>
  <text x="62" y="373.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11.5">Offline analysis on Linux, macOS, and Windows  |  Pinned blindgate-evidence/1  |  WASM VirtualFs ready</text>
</svg>
"""


def render_gate_truth_arc_svg(mode: str) -> str:
    p = THEMES[mode]
    cards = [
        ("01", "stillgate", "Did it run?", ["Reconciles required", "checks, workflows,", "and run history"], False),
        ("02", "finaltree", "What did it run on?", ["Verifies the exact", "tree CI evaluated", "vs merged"], False),
        ("03", "blindgate", "What did it read?", ["Diffs strace file", "reads against", "claimed surfaces"], True),
        ("04", "ostensible", "Can the test fail?", ["Scans mock", "tautologies and", "runs 4-family", "mutants"], False),
        ("05", "canaryfield", "Does CI catch bugs?", ["Plants 260+ defect", "classes to score", "gate catch rates"], False),
        ("06", "greenharvest", "Does it earn runtime?", ["Weighs marginal", "catch value per", "second of CI time"], False),
    ]
    blocks = []
    for idx, (num, name, q, lines, active) in enumerate(cards):
        x = 24 + idx * 153
        fill = p["blue_bg"] if active else p["surface"]
        stroke = p["accent"] if active else p["stroke"]
        sw = "2.2" if active else "1.3"
        q_fill = p["accent"] if active else p["title"]
        badge = (
            f'<rect x="{x+12}" y="100" width="68" height="20" rx="10" fill="{p["accent"]}"/>'
            f'<text x="{x+46}" y="113.5" text-anchor="middle" fill="{p["bg0"]}" font-family="{FONT_MONO}" font-size="9.5" font-weight="800">THIS REPO</text>'
            if active
            else f'<text x="{x+12}" y="114" fill="{p["muted"]}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{num}</text>'
        )
        tspans = "".join(
            f'<tspan x="{x+12}" dy="{0 if i == 0 else 16}">{ln}</tspan>'
            for i, ln in enumerate(lines)
        )
        blocks.append(
            f'<rect x="{x}" y="88" width="143" height="196" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>'
            f'{badge}'
            f'<text x="{x+12}" y="144" fill="{p["title"]}" font-family="{FONT_MONO}" font-size="14" font-weight="750">{name}</text>'
            f'<text x="{x+12}" y="168" fill="{q_fill}" font-family="{FONT_SANS}" font-size="12.5" font-weight="700">{q}</text>'
            f'<line x1="{x+12}" y1="180" x2="{x+131}" y2="180" stroke="{p["stroke"]}" stroke-width="1"/>'
            f'<text x="{x+12}" y="202" fill="{p["body"]}" font-family="{FONT_SANS}" font-size="11.5">{tspans}</text>'
        )
    joined = "\n  ".join(blocks)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 310" width="960" height="310" role="img" aria-label="Gate Truth verification suite architecture">
  <title>The Gate Truth verification arc showing where blindgate sits among its siblings</title>
  <rect width="960" height="310" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="26" y="38" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">THE GATE TRUTH SUITE  /  SIX ORTHOGONAL QUESTIONS</text>
  <text x="26" y="66" fill="{p['title']}" font-family="{FONT_SANS}" font-size="19" font-weight="750">A green merge button is an assumption until every layer of the gate is proven.</text>
  {joined}
</svg>
"""


def render_social_card_svg() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="blindgate social card">
  <title>blindgate {VERSION_TAG} - Syscall-level read-set verification for CI gates</title>
  <defs>
    <radialGradient id="sc-glow" cx="24%" cy="34%" r="58%">
      <stop offset="0%" stop-color="#0d2b45"/>
      <stop offset="55%" stop-color="#0b1322"/>
      <stop offset="100%" stop-color="#070b14"/>
    </radialGradient>
    <pattern id="sc-dots" width="28" height="28" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.15" fill="#23324a"/>
    </pattern>
  </defs>
  <rect width="1280" height="640" fill="url(#sc-glow)"/>
  <rect width="1280" height="640" fill="url(#sc-dots)" opacity="0.65"/>

  <text x="58" y="68" fill="#94a3b8" font-family="{FONT_MONO}" font-size="19" font-weight="600">github.com/david-engelmann/blindgate</text>
  <rect x="1116" y="42" width="106" height="36" rx="18" fill="#0d2538" stroke="#38bdf8" stroke-width="1.5"/>
  <text x="1169" y="66" text-anchor="middle" fill="#7dd3fc" font-family="{FONT_MONO}" font-size="16" font-weight="700">{VERSION_TAG}</text>

  <g transform="translate(58, 178)">
    <rect x="0" y="0" width="74" height="74" rx="18" fill="#0f172a" stroke="#38bdf8" stroke-width="2.6"/>
    <path d="M13 37 Q37 16 61 37 Q37 58 13 37 Z" fill="none" stroke="#f8fafc" stroke-width="3.6" stroke-linejoin="round"/>
    <circle cx="37" cy="37" r="10.5" fill="#38bdf8"/>
    <circle cx="37" cy="37" r="4.8" fill="#0b101b"/>
    <circle cx="40" cy="34" r="2.2" fill="#f8fafc"/>
  </g>

  <text x="152" y="236" fill="#f8fafc" font-family="{FONT_SANS}" font-size="68" font-weight="800" letter-spacing="-1.6">blindgate</text>
  <text x="58" y="308" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">Trace what a CI gate actually</text>
  <text x="58" y="350" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">opened at the syscall boundary</text>
  <text x="58" y="400" fill="#94a3b8" font-family="{FONT_SANS}" font-size="20">Reconstruct per-PID descriptors, symlinks, and openat2 resolve</text>
  <text x="58" y="429" fill="#94a3b8" font-family="{FONT_SANS}" font-size="20">bounds, and convict any check whose reads miss its surface.</text>

  <rect x="708" y="182" width="514" height="278" rx="18" fill="#10192b" stroke="#263650" stroke-width="1.6"/>
  <rect x="728" y="204" width="474" height="52" rx="10" fill="#0c291a" stroke="#22c55e" stroke-width="1.4"/>
  <text x="748" y="236" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="16">unit-tests · src/**</text>
  <text x="1182" y="236" text-anchor="end" fill="#86efac" font-family="{FONT_MONO}" font-size="16" font-weight="750">PROVEN (3 reads)</text>

  <rect x="728" y="268" width="474" height="52" rx="10" fill="#311217" stroke="#f87171" stroke-width="1.4"/>
  <text x="748" y="300" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="16">docs-check · docs/*.md</text>
  <text x="1182" y="300" text-anchor="end" fill="#fca5a5" font-family="{FONT_MONO}" font-size="16" font-weight="750">UNPROVEN (0 hits)</text>

  <rect x="728" y="332" width="474" height="52" rx="10" fill="#2a1622" stroke="#fb7185" stroke-width="1.4"/>
  <text x="748" y="364" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="16">escape.md -&gt; /etc/passwd</text>
  <text x="1182" y="364" text-anchor="end" fill="#fda4af" font-family="{FONT_MONO}" font-size="16" font-weight="750">OUTSIDE_READ</text>

  <rect x="728" y="396" width="474" height="46" rx="10" fill="#0d2538" stroke="#38bdf8" stroke-width="1.4"/>
  <text x="748" y="424" fill="#7dd3fc" font-family="{FONT_MONO}" font-size="15.5" font-weight="700">--check -&gt; EXIT 1</text>
  <text x="1182" y="424" text-anchor="end" fill="#cbd5e1" font-family="{FONT_MONO}" font-size="15">blindgate-evidence/1</text>

  <rect x="58" y="532" width="188" height="44" rx="22" fill="#0d2538" stroke="#38bdf8" stroke-width="1.4"/>
  <text x="152" y="560" text-anchor="middle" fill="#7dd3fc" font-family="{FONT_MONO}" font-size="15" font-weight="700">Zero-Dep Rust</text>

  <rect x="262" y="532" width="218" height="44" rx="22" fill="#131c2e" stroke="#334155" stroke-width="1.3"/>
  <text x="371" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">Linux / macOS / Win</text>

  <rect x="496" y="532" width="194" height="44" rx="22" fill="#131c2e" stroke="#334155" stroke-width="1.3"/>
  <text x="593" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">WASM Playground</text>

  <rect x="706" y="532" width="184" height="44" rx="22" fill="#131c2e" stroke="#334155" stroke-width="1.3"/>
  <text x="798" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">GitHub Action</text>

  <rect x="906" y="532" width="248" height="44" rx="22" fill="#131c2e" stroke="#334155" stroke-width="1.3"/>
  <text x="1030" y="560" text-anchor="middle" fill="#e2e8f0" font-family="{FONT_MONO}" font-size="15" font-weight="600">55k+ syscalls/sec</text>
</svg>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", data[16:24])
    return width, height


def chrome_render_svg_to_png(svg_path: Path, png_path: Path, width: int, height: int) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html = tmp / "render.html"
        svg_uri = svg_path.resolve().as_uri()
        html.write_text(
            f"""<!DOCTYPE html><html><body style="margin:0;padding:0;overflow:hidden;background:transparent;">
<img src="{svg_uri}" style="display:block;width:{width}px;height:{height}px;">
</body></html>""",
            encoding="utf-8",
        )
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                "--default-background-color=00000000",
                f"--window-size={width},{height}",
                f"--screenshot={png_path}",
                html.resolve().as_uri(),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    got_w, got_h = png_dimensions(png_path)
    assert (got_w, got_h) == (width, height), f"expected {width}x{height}, got {got_w}x{got_h}"


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real blindgate commands against examples/ to produce an authentic asciinema v2 cast."""
    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    _, txt_out = run_cli([
        "--workflow", "examples/workflow.yml",
        "--config", "examples/blindgate.yml",
        "--trace", "examples/trace.log",
        "--root", "examples",
    ])
    chk_code, _ = run_cli([
        "--check",
        "--workflow", "examples/workflow.yml",
        "--config", "examples/blindgate.yml",
        "--trace", "examples/trace.log",
        "--root", "examples",
    ])
    _, ev_out = run_cli([
        "--evidence",
        "--workflow", "examples/workflow.yml",
        "--config", "examples/blindgate.yml",
        "--trace", "examples/trace.log",
        "--root", "examples",
    ])

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.035) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;36m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.018)
        emit("\r\n", 0.14)

    emit(
        f"\x1b[2J\x1b[H\x1b[1;34m# {ver_out} | syscall read-set vs claimed surface verification\x1b[0m\r\n\r\n",
        0.15,
    )

    type_cmd("blindgate --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples")
    colored_txt = []
    for ln in txt_out.splitlines():
        if "proven" in ln and "unproven" not in ln:
            colored_txt.append(f"\x1b[1;32m{ln}\x1b[0m")
        elif "unproven" in ln:
            colored_txt.append(f"\x1b[1;31m{ln}\x1b[0m")
        elif ln.startswith("check"):
            colored_txt.append(f"\x1b[1;37m{ln}\x1b[0m")
        else:
            colored_txt.append(ln)
    emit("\r\n".join(colored_txt[:15]) + "\r\n", 0.2)
    emit("\r\n".join(colored_txt[15:]) + "\r\n\r\n", 2.1)

    type_cmd("blindgate --check --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples > /dev/null; echo \"exit $?\"")
    emit(f"\x1b[1;31mexit {chk_code}\x1b[0m  \x1b[33m# docs-check exited 0 in CI without reading docs/*.md\x1b[0m\r\n\r\n", 1.8)

    type_cmd("blindgate --evidence --workflow examples/workflow.yml --config examples/blindgate.yml --trace examples/trace.log --root examples")
    ev_lines = ev_out.splitlines()
    emit("\x1b[36m" + "\r\n".join(ev_lines[:18]) + "\x1b[0m\r\n", 2.2)

    cast_path = scratch / "money-shot.cast"
    header = json.dumps({"version": 2, "width": 112, "height": 34, "title": f"blindgate {VERSION_TAG}"})
    lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "blindgate"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        gif_path = DOCS_MEDIA / "money-shot.gif"
        poster_path = DOCS_MEDIA / "money-shot-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "112",
                "--rows",
                "34",
                str(cast_path),
                str(gif_path),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(gif_path),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from money-shot.gif"
        # Pick the frame right after the text report & --check exit 1 banner.
        mid_idx = max(0, int(len(all_frames) * 0.68))
        shutil.copyfile(all_frames[mid_idx], poster_path)
        assert gif_path.stat().st_size < 2_500_000, f"money-shot.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_MEDIA / "social-card.svg": render_social_card_svg(),
    }
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"blindgate-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"hero-{mode}.svg"] = render_hero_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"gate-truth-arc-{mode}.svg"] = render_gate_truth_arc_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    ET.fromstring(path.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description="Render deterministic blindgate brand visuals and money shot")
    parser.add_argument("--skip-gif", action="store_true", help="Only render SVGs and PNGs")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
        validate_svg_file(path)

    chrome_render_svg_to_png(DOCS_MEDIA / "icon.svg", DOCS_MEDIA / "icon.png", 512, 512)
    chrome_render_svg_to_png(DOCS_MEDIA / "social-card.svg", DOCS_MEDIA / "social-card.png", 1280, 640)

    if not args.skip_gif:
        render_demo_gif_and_poster()

    print(f"Rendered blindgate {VERSION_TAG} assets in {DOCS_MEDIA}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
