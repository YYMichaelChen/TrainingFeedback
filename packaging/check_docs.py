"""Validate tracked documentation links, repository paths, and identity claims."""

from __future__ import annotations

import json
import re
import subprocess
import tomllib
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
MARKDOWN_LINK = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
REPOSITORY_PATH = re.compile(r"`((?:src-tauri|web|packaging|docs|content)/[^`\r\n]+)`")
HEADING = re.compile(r"^#{1,6}\s+(.+?)\s*$")
EXPLICIT_ID = re.compile(r"<a\s+id=[\"']([^\"']+)[\"']\s*>", re.IGNORECASE)
EXTERNAL_PREFIXES = ("http://", "https://", "mailto:", "data:", "codex:", "plugin:")


def _git_markdown_files() -> list[Path]:
    result = subprocess.run(
        [
            "git",
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            "*.md",
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    # Git also lists old index paths during an unstaged move. Check the working tree.
    paths = (ROOT / line for line in result.stdout.splitlines() if line)
    return sorted(path for path in paths if path.is_file())


def _slug(value: str) -> str:
    value = re.sub(r"<[^>]+>", "", value).strip().lower()
    value = re.sub(r"[^\w\- ]", "", value, flags=re.UNICODE)
    return re.sub(r" +", "-", value)


def _anchors(path: Path) -> set[str]:
    anchors: set[str] = set()
    counts: dict[str, int] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        anchors.update(match.group(1) for match in EXPLICIT_ID.finditer(line))
        heading = HEADING.match(line)
        if not heading:
            continue
        base = _slug(heading.group(1))
        count = counts.get(base, 0)
        counts[base] = count + 1
        anchors.add(base if count == 0 else f"{base}-{count}")
    return anchors


def _link_target(raw: str) -> str:
    raw = raw.strip()
    if raw.startswith("<") and raw.endswith(">"):
        raw = raw[1:-1]
    if " " in raw and not raw.startswith(EXTERNAL_PREFIXES):
        raw = raw.split(" ", 1)[0]
    return unquote(raw)


def check_markdown_links(files: list[Path]) -> list[str]:
    errors: list[str] = []
    anchor_cache: dict[Path, set[str]] = {}
    for path in files:
        text = path.read_text(encoding="utf-8")
        for match in MARKDOWN_LINK.finditer(text):
            raw = _link_target(match.group(1))
            if not raw or raw.startswith(EXTERNAL_PREFIXES):
                continue
            target_text, _, fragment = raw.partition("#")
            target = path if not target_text else (path.parent / target_text).resolve()
            if not target.exists():
                errors.append(f"{path.relative_to(ROOT)}: missing link target {raw}")
                continue
            if fragment and target.is_file() and target.suffix.lower() == ".md":
                if target not in anchor_cache:
                    anchor_cache[target] = _anchors(target)
                anchors = anchor_cache[target]
                if fragment not in anchors:
                    errors.append(f"{path.relative_to(ROOT)}: missing anchor {raw}")
    return errors


def check_repository_paths(files: list[Path]) -> list[str]:
    errors: list[str] = []
    for path in files:
        text = path.read_text(encoding="utf-8")
        for match in REPOSITORY_PATH.finditer(text):
            raw = match.group(1).rstrip("/\\")
            if any(marker in raw for marker in ("<", ">", "*", "...")):
                continue
            target = ROOT.joinpath(*raw.split("/"))
            if not target.exists():
                errors.append(f"{path.relative_to(ROOT)}: missing repository path {raw}")
    return errors


def check_exercises(catalog: dict) -> list[str]:
    text = (ROOT / "docs/exercises.md").read_text(encoding="utf-8")
    entries = [entry["content"] for entry in catalog["entries"]]
    counts = {"main": 0, "supporting": 0}
    errors = []
    for category, heading in (("main", "主训练动作"), ("supporting", "辅助动作")):
        section = text.partition(f"## {heading}\n")[2].partition("\n## ")[0]
        expected = sorted(e["canonical_name"] for e in entries if e["category"] == category)
        actual = re.findall(r"^\| ([^|]+?) \|", section, re.MULTILINE)
        if sorted(actual[2:]) != expected:
            errors.append(f"docs/exercises.md: {heading}名称与清单不符")
        counts[category] = len(expected)
    standalone = sum(not e["classification"]["family_key"] for e in entries)
    summary = (
        f"共 {counts['main']} 个主动作、{counts['supporting']} 个辅助动作、"
        f"{len(catalog['families'])} 个动作族及 {standalone} 个独立动作"
    )
    if summary not in text:
        errors.append(f"docs/exercises.md: 统计应为{summary}")
    return errors


def check_identities() -> list[str]:
    errors: list[str] = []
    desktop = ROOT / "src-tauri"
    app = tomllib.loads((desktop / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    packages = tomllib.loads((desktop / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    if not any(p["name"] == "training-feedback-desktop" and p["version"] == app for p in packages):
        errors.append("desktop application version missing from Cargo.lock")
    storage = (desktop / "src/storage/mod.rs").read_text(encoding="utf-8")
    root_format = re.search(r'const FORMAT: &str = "([^"]+)";', storage)
    layout = re.search(r"const FORMAT_VERSION: u32 = (\d+);", storage)
    db = re.search(r"const SCHEMA: u32 = (\d+);", storage)
    catalog = json.loads((ROOT / "content/catalog.json").read_text(encoding="utf-8"))
    content = catalog["version"]
    errors.extend(check_exercises(catalog))
    index = (ROOT / "docs/versions.md").read_text(encoding="utf-8")

    latest = next((line for line in index.splitlines() if line.startswith("| Phase ")), "")
    exchange = (desktop / "src/exchange.rs").read_text(encoding="utf-8")
    contracts = re.search(r"const EXCHANGE_SCHEMA_VERSION: u32 = (\d+);", exchange)
    if not contracts or f"计划与证据合同均为 `{contracts[1]}`" not in latest:
        errors.append("desktop plan/evidence contract version missing from support row")
    if not (root_format and layout and db):
        errors.append("missing desktop storage identity constants")
    else:
        claims = (
            f"| `{app}` |",
            f"`{root_format[1]}`，格式 `{layout[1]}`",
            f"[仅 `{db[1]}`]",
            f"动作内容 `{content}`",
        )
        for claim in claims:
            if claim not in latest:
                errors.append(f"desktop support row missing identity claim {claim}")

    return errors


def main() -> int:
    files = _git_markdown_files()
    errors = check_markdown_links(files)
    errors.extend(check_repository_paths(files))
    errors.extend(check_identities())
    if errors:
        print("Documentation checks failed:")
        for error in sorted(set(errors)):
            print(f"- {error}")
        return 1
    print(f"Documentation checks passed for {len(files)} Markdown files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
