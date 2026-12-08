"""Builds site/components/index.html from the kit's own list (skills/benthic/reference/components.md,
made from `benthic::catalogue()`): every component on its own small card (an icon, its name, one
line, its line of code to copy), in categories and an order meant for reading, not the modules'.

Run: python3 site/scripts/build-components.py
"""
import html
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), "../.."))

# The order a person meets the kit in, with each piece's icon (from the kit's 1013).
CATEGORIES = [
    ("Layout", "columns-2", [("Row", "columns-2"), ("Column", "rows-2"), ("Stack", "layers"), ("Spacer", "arrow-left-right"), ("Surface", "card"), ("Reorder", "grip-horizontal"), ("Egui", "code")]),
    ("Buttons and choices", "cursor", [("Button", "cursor"), ("IconButton", "settings"), ("Toggle", "toggle-left"), ("Checkbox", "check-square"), ("Radio", "check"), ("Segmented", "tabs"), ("Slider", "sliders"), ("RangeSlider", "arrow-left-right"), ("Swatches", "palette")]),
    ("Text and fields", "text", [("Text", "text"), ("TextField", "text-cursor"), ("SearchField", "search"), ("NumberField", "hash"), ("DatePicker", "calendar-range"), ("TimeField", "clock"), ("TagField", "tag"), ("HexField", "eyedropper"), ("ShortcutField", "keyboard"), ("FileDrop", "upload")]),
    ("Small marks", "tag", [("Badge", "seal-check"), ("Chip", "chip"), ("count_on", "bell"), ("tooltip", "info"), ("Divider", "minus")]),
    ("Feedback", "bell-ring", [("Progress", "in-progress"), ("Loader", "loader"), ("Skeleton", "frame"), ("Toasts", "bell-ring"), ("mark", "success"), ("EmptyState", "inbox")]),
    ("Menus and overlays", "menu", [("Menu", "more"), ("Select", "select"), ("Combobox", "list"), ("Popover", "chat"), ("Dialog", "window"), ("Sheet", "sidebar-right"), ("CommandPalette", "command")]),
    ("Navigation", "sidebar", [("Sidebar", "sidebar"), ("Toolbar", "panel-top"), ("ToolButton", "pen-tool"), ("Tabs", "tabs"), ("Breadcrumbs", "arrow-right"), ("Tree", "list-tree"), ("MenuBar", "menu"), ("Inspector", "inspect")]),
    ("Data", "chart", [("Table", "table"), ("Stat", "gauge"), ("BarChart", "chart"), ("LineChart", "chart-line"), ("Graph", "flow")]),
    ("People", "users", [("Avatar", "user-circle"), ("AvatarGroup", "users"), ("blob", "smile")]),
    ("Icons", "star", [("Icon", "star"), ("MorphIcon", "refresh")]),
    ("Motion", "swap", [("Pages", "swap")]),
    ("Glass", "sparkles", [("Material", "colours"), ("Lens", "zoom-in"), ("TabBar", "panel-float")]),
    ("Window", "window-maximize", [("unified", "window-maximize"), ("Captions", "window")]),
]

# A card the catalogue does not hold: the blob characters (Sagi: show them, they are cute).
EXTRA = {
    "blob": ("Blob characters", "people", "A character for every name, the same face every time, on a disc of its colour.", 'Avatar::blob_of("Noa Levi").size(56.0)'),
}


def catalogue():
    text = open(os.path.join(ROOT, "skills/benthic/reference/components.md"), encoding="utf-8").read()
    out, module = {}, None
    lines = text.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"^## `benthic::(\w+)`", line)
        if m:
            module = m.group(1)
            continue
        m = re.match(r"^- \*\*`([^`]+)`\*\*: (.*)", line)
        if m:
            example = lines[i + 1].strip().strip("`") if i + 1 < len(lines) else ""
            out[m.group(1)] = (m.group(1), module, m.group(2).rstrip("."), example)
    return out


def icons():
    text = open(os.path.join(ROOT, "skills/benthic/reference/icons.md"), encoding="utf-8").read()
    return set(re.findall(r"^- `([a-z0-9-]+)`", text, re.M))


def short(what):
    """The line on the card: the description up to its first colon or semicolon."""
    return re.split(r"[:;]", what)[0].strip()


def main():
    cat, known = catalogue(), icons()
    placed = [k for _, _, items in CATEGORIES for k, _ in items if k not in EXTRA]
    missing = sorted(set(cat) - set(placed))
    unknown = sorted(set(placed) - set(cat))
    bad_icons = sorted({i for _, ci, items in CATEGORIES for i in [ci] + [ic for _, ic in items] if i not in known})
    if missing or unknown or bad_icons:
        sys.exit(f"not placed: {missing}; not in the kit: {unknown}; icons not drawn: {bad_icons}")

    side, sections = [], []
    for title, icon, items in CATEGORIES:
        slug = re.sub(r"[^a-z]+", "-", title.lower()).strip("-")
        side.append(f'<a href="#{slug}"><span class="ico" style="--i:url(/benthic/assets/icons/{icon}.png)"></span>{html.escape(title)}<em>{len(items)}</em></a>')
        cards = []
        for key, ic in items:
            name, module, what, example = EXTRA.get(key) or cat[key]
            ex = html.escape(example, quote=True)
            cards.append(
                f'<article class="cc"><div class="ic"><span class="ico" style="--i:url(/benthic/assets/icons/{ic}.png)"></span></div>'
                f'<b>{html.escape(name)}</b><span>{html.escape(short(what))}</span>'
                f'<button class="code" data-copy="{ex}" aria-label="Copy {html.escape(name)}\'s code"><code>{ex}</code>'
                f'<i class="ico" style="--i:url(/benthic/assets/icons/copy.png)"></i></button></article>'
            )
        sections.append(f'<section id="{slug}"><h2><span class="ico" style="--i:url(/benthic/assets/icons/{icon}.png)"></span>{html.escape(title)}<em>{len(items)}</em></h2><div class="grid">{"".join(cards)}</div></section>')

    page = open(os.path.join(ROOT, "site/scripts/components.template.html"), encoding="utf-8").read()
    page = page.replace("{{SIDE}}", "\n".join(side)).replace("{{SECTIONS}}", "\n".join(sections))
    page = page.replace("{{COUNT}}", str(len(placed)))
    open(os.path.join(ROOT, "site/components/index.html"), "w", encoding="utf-8").write(page)
    print(f"{len(placed)} components and {len(EXTRA)} more, in {len(CATEGORIES)} categories.")


main()
