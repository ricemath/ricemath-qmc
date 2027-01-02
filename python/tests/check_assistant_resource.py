"""Check assistant metadata through the package resource API, including installed wheels."""

import json
import sys
from importlib.resources import files
from pathlib import Path


def main() -> None:
    """Given a package, when its resource is opened, then it equals the documented catalogue."""
    expected = Path(sys.argv[1]).read_bytes()
    actual = files("pyrmathqmc").joinpath("assistant.json").read_bytes()
    assert actual == expected, "assistant.json differs from the documented catalogue"
    data = json.loads(actual)
    assert data["library"] == "pyrmathqmc"
    assert data["functions"], "assistant.json has no functions"
    print("assistant resource: equal to docs/assistant/functions.json")


if __name__ == "__main__":
    main()
