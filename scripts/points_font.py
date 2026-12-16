# /// script
# requires-python = ">=3.12"
# dependencies = ["fonttools==4.60.1", "uharfbuzz==0.51.6"]
# ///
"""Build the font of the layout for points, scripts/points_font.ttf.

    uv run --script scripts/points_font.py

LiveSplit colours a time, and not a text a module sends. It does draw a font
that has colours. So this font reads what it shows:

- after a `+`, a number is green, and after a `−`, it is red;
- after a word joiner, U+2060, a number is twice as large, half the size of the timer.

The glyphs are those of Fira Sans, the font LiveSplit uses. Its license, the
SIL Open Font License, lets a changed copy be shared under another name.
"""

import hashlib
import io
import urllib.request
from pathlib import Path

import uharfbuzz
from fontTools.colorLib.builder import buildCOLR, buildCPAL
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

SOURCE = "https://raw.githubusercontent.com/google/fonts/413dae4776d9fd4fdda7651041994200d1d87a76/ofl/firasans/"
REGULAR = (
    "FiraSans-Regular.ttf",
    "c29556a2719bf613ef3d5e070e40d903a8965d9c081beca1375dc1e6e0f93c23",
)
BOLD = (
    "FiraSans-Bold.ttf",
    "a4d8e149ecdd4874a0726eb0af894488b3b31c423d6b0017c8f415ed1b795b45",
)
FONT = Path(__file__).with_suffix(".ttf")

FAMILY = "Hammerfest Points"
COPYRIGHT = (
    "Digitized data copyright (c) 2012-2015, The Mozilla Foundation and Telefonica S.A. "
    "Changed for the Hammerfest autosplitter: colours, and large digits."
)
LICENSE = (
    "Licensed under the SIL Open Font License, version 1.1: https://openfontlicense.org"
)

UNITS_PER_EM = 1000
# LiveSplit writes a text at 0.6 of a row of 24 pixels, and the timer at 60
# pixels. The score takes half of that: a whole timer was too much.
LARGE = (30 / 24) / 0.6
# The green LiveSplit gives to a time ahead, and a red lighter than its own: the
# row in progress is blue, and often behind.
GREEN, RED = (0.0, 0.8, 0.2133, 1.0), (1.0, 0.3, 0.3, 1.0)

DIGITS = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
]  # fmt: skip
# It is not seen, and neither of the fonts has it.
WORD_JOINER = "\u2060"
CHARACTERS = {
    " ": "space",
    "\u00a0": "nobreakspace",
    WORD_JOINER: "wordjoiner",
    "+": "plus",
    "−": "minus",
    "-": "hyphen",
    ".": "period",
    ",": "comma",
    ":": "colon",
    "…": "ellipsis",
} | {str(value): name for value, name in enumerate(DIGITS)}
IN_A_NUMBER = [*DIGITS, "nobreakspace"]
SHOWN_LARGE = [*IN_A_NUMBER, "minus", "hyphen"]

FEATURES = """
@number = [{number}];
@green = [{green}];
@red = [{red}];
@small = [{small}];
@large = [{large}];

lookup to_green {{ sub [plus @number] by [plus.green @green]; }} to_green;
lookup to_red {{ sub [minus @number] by [minus.red @red]; }} to_red;
lookup to_large {{ sub @small by @large; }} to_large;

feature calt {{
    lookup large {{
        sub wordjoiner @small' lookup to_large;
        sub @large @small' lookup to_large;
    }} large;
    lookup colours {{
        sub plus' lookup to_green @number;
        sub [plus.green @green] @number' lookup to_green;
        sub minus' lookup to_red @number;
        sub [minus.red @red] @number' lookup to_red;
    }} colours;
}} calt;
"""


def download(name: str, sha256: str) -> TTFont:
    with urllib.request.urlopen(SOURCE + name) as answer:
        content = answer.read()
    if hashlib.sha256(content).hexdigest() != sha256:
        raise SystemExit(f"{name} is not the file this script was written for")
    return TTFont(io.BytesIO(content))


class Drawing:
    """The glyphs of the new font, as they are drawn one after the other."""

    def __init__(self) -> None:
        self.outlines = {".notdef": TTGlyphPen(None).glyph()}
        self.widths = {".notdef": UNITS_PER_EM // 2}

    def copy(
        self, source: TTFont, character: str, name: str, scale: float, width: int
    ) -> None:
        """Draws a character in the middle of a width."""
        drawn = source.getBestCmap()[ord(character)]
        glyphs = source.getGlyphSet()
        pen = TTGlyphPen(None)
        margin = (width - glyphs[drawn].width * scale) / 2
        outline = DecomposingRecordingPen(glyphs)
        glyphs[drawn].draw(outline)
        outline.replay(TransformPen(pen, (scale, 0, 0, scale, margin, 0)))
        self.outlines[name] = pen.glyph()
        self.widths[name] = width


def width_of(source: TTFont, character: str) -> int:
    """LiveSplit lines its digits up: all of them are as wide as the widest."""
    alike = "0123456789" if character.isdigit() else character
    cmap = source.getBestCmap()
    return max(source["hmtx"][cmap[ord(one)]][0] for one in alike)


def build() -> None:
    regular, bold = download(*REGULAR), download(*BOLD)
    drawing = Drawing()
    drawing.outlines["wordjoiner"] = TTGlyphPen(None).glyph()
    drawing.widths["wordjoiner"] = 0
    for character, name in CHARACTERS.items():
        if character == WORD_JOINER:
            continue
        width = width_of(regular, character)
        drawing.copy(regular, character, name, 1, width)
        if name in [*IN_A_NUMBER, "plus"]:
            drawing.copy(regular, character, f"{name}.green", 1, width)
        if name in [*IN_A_NUMBER, "minus"]:
            drawing.copy(regular, character, f"{name}.red", 1, width)
        if name in SHOWN_LARGE:
            large_width = round(width_of(bold, character) * LARGE)
            drawing.copy(bold, character, f"{name}.large", LARGE, large_width)

    font = FontBuilder(UNITS_PER_EM, isTTF=True)
    font.setupGlyphOrder(list(drawing.outlines))
    font.setupCharacterMap(
        {ord(character): name for character, name in CHARACTERS.items()}
    )
    font.setupGlyf(drawing.outlines)
    left_sides = font.font["glyf"]
    font.setupHorizontalMetrics(
        {
            name: (width, getattr(left_sides[name], "xMin", 0))
            for name, width in drawing.widths.items()
        }
    )
    metrics = regular["hhea"]
    font.setupHorizontalHeader(ascent=metrics.ascent, descent=metrics.descent)
    font.setupNameTable(
        {
            "copyright": COPYRIGHT,
            "familyName": FAMILY,
            "styleName": "Regular",
            "uniqueFontIdentifier": f"{FAMILY} 1",
            "fullName": FAMILY,
            "version": "Version 1.000",
            "psName": FAMILY.replace(" ", ""),
            "licenseDescription": LICENSE,
            "licenseInfoURL": "https://openfontlicense.org",
        }
    )
    font.setupOS2(
        sTypoAscender=metrics.ascent,
        sTypoDescender=metrics.descent,
        usWinAscent=metrics.ascent,
        usWinDescent=-metrics.descent,
    )
    font.setupPost()

    suffixed = {
        kind: " ".join(f"{name}.{kind}" for name in IN_A_NUMBER)
        for kind in ("green", "red")
    }
    addOpenTypeFeaturesFromString(
        font.font,
        FEATURES.format(
            number=" ".join(IN_A_NUMBER),
            small=" ".join(SHOWN_LARGE),
            large=" ".join(f"{name}.large" for name in SHOWN_LARGE),
            **suffixed,
        ),
    )
    palette = {"green": 0, "red": 1}
    layers = {
        name: [(name, palette[kind])]
        for name in drawing.outlines
        if (kind := name.partition(".")[2]) in palette
    }
    font.font["COLR"] = buildCOLR(layers, version=0)
    font.font["CPAL"] = buildCPAL([[GREEN, RED]])
    # The same bytes on every run.
    font.font["head"].created = font.font["head"].modified = 0
    font.font.recalcTimestamp = False
    font.save(FONT)


def suffixes_of(text: str) -> set[str]:
    """What the font does to the glyphs of a text: green, red, large, or ""."""
    font = uharfbuzz.Font(uharfbuzz.Face(FONT.read_bytes()))
    buffer = uharfbuzz.Buffer()
    buffer.add_str(text)
    buffer.guess_segment_properties()
    uharfbuzz.shape(font, buffer)
    names = [font.glyph_to_string(glyph.codepoint) for glyph in buffer.glyph_infos]
    return {name.partition(".")[2] for name in names}


def check() -> None:
    """Reads the texts the module sends: see src/points/display.rs."""
    for text, expected in {
        "+1\u00a0154\u00a0800": {"green"},
        "−1\u00a0300": {"red"},
        "1\u00a0154\u00a0800": {""},
        "0": {""},
        "-": {""},
        # The word joiner keeps its own glyph, which draws nothing.
        f"{WORD_JOINER}1\u00a0162\u00a0500": {"", "large"},
        f"{WORD_JOINER}-": {"", "large"},
    }.items():
        if suffixes_of(text) != expected:
            raise SystemExit(f"{text!r} is shown as {suffixes_of(text)}")


if __name__ == "__main__":
    build()
    check()
