"""Run the Python code in the docs and the example scripts.

Each page's ```python blocks run in order in one namespace, the way a reader
would paste them, so a block may use names from an earlier block on the same
page. The tests skip themselves when the docs are not next to the package,
for example when running from an unpacked source distribution.
"""

import contextlib
import importlib.util
import io
import re
import runpy
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
DOCS = REPO / "docs" / "source"
EXAMPLES = REPO / "ferriq-py" / "examples"

PAGES = sorted(DOCS.rglob("*.md")) + [REPO / "README.md"] if DOCS.is_dir() else []
PAGES = [p for p in PAGES if p.is_file() and "```python" in p.read_text(encoding="utf-8")]
SCRIPTS = sorted(EXAMPLES.glob("*.py")) if EXAMPLES.is_dir() else []

BLOCK = re.compile(r"```python\n(.*?)```", re.S)


def _ids(paths):
    return [str(p.relative_to(REPO)) for p in paths]


@pytest.mark.skipif(not PAGES, reason="docs are not next to the package")
@pytest.mark.parametrize("page", PAGES, ids=_ids(PAGES))
def test_docs_python_blocks_run(page):
    text = page.read_text(encoding="utf-8")
    if "import qiskit" in text or "from qiskit" in text:
        if importlib.util.find_spec("qiskit") is None:
            pytest.skip("needs qiskit")
    namespace = {"__name__": "__docs__"}
    for number, block in enumerate(BLOCK.findall(text)):
        code = compile(block, f"{page.relative_to(REPO)} (python block {number})", "exec")
        with contextlib.redirect_stdout(io.StringIO()):
            exec(code, namespace)


@pytest.mark.skipif(not SCRIPTS, reason="examples are not next to the package")
@pytest.mark.parametrize("script", SCRIPTS, ids=_ids(SCRIPTS))
def test_example_scripts_run(script):
    with contextlib.redirect_stdout(io.StringIO()):
        runpy.run_path(str(script), run_name="__main__")
