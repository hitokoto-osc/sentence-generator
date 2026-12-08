"""Prepend a rendered release section without rewriting older entries."""

import argparse
import re
from pathlib import Path


HEADING = re.compile(r"^## \[([^\]]+)\] - \d{4}-\d{2}-\d{2}$", re.MULTILINE)


def record(changelog: Path, section_file: Path, tag: str) -> None:
    version = tag.removeprefix("bundle-parser-js-").removeprefix("v")
    section = section_file.read_text(encoding="utf-8").strip() + "\n"
    headings = list(HEADING.finditer(section))
    if len(headings) != 1 or headings[0].start() != 0 or headings[0][1] != version:
        raise ValueError(f"Expected exactly one release section for {tag}")

    existing = changelog.read_text(encoding="utf-8")
    history = list(HEADING.finditer(existing))
    if not history or not existing.startswith("# Changelog\n"):
        raise ValueError(f"Invalid changelog: {changelog}")

    # Rerunning a release after the branch update must not duplicate a section.
    for index, heading in enumerate(history):
        if heading[1] == version:
            end = history[index + 1].start() if index + 1 < len(history) else len(existing)
            if existing[heading.start():end].strip() != section.strip():
                raise ValueError(f"Conflicting existing section for {tag}")
            break
    else:
        start = history[0].start()
        updated = existing[:start] + section + "\n" + existing[start:]
        changelog.write_text(updated, encoding="utf-8", newline="\n")

    # This exact section is also used as the GitHub Release body.
    section_file.write_text(section, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("changelog", type=Path)
    parser.add_argument("section", type=Path)
    parser.add_argument("tag")
    args = parser.parse_args()
    record(args.changelog, args.section, args.tag)
