# Copyright (c) 2026 Kevin J. Rice
"""Build a platform wheel of pyrmqmc that holds the C library of `capi/`."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools < 70.1
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent


def library_name() -> str:
    """Return the file name of the C shared library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_qmc_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_qmc_capi.dll"
    return "libricemath_qmc_capi.so"


class BuildPyWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of `pyrmqmc/_lib/`."""

    def run(self) -> None:
        """Run the normal build, then add the C library."""
        super().run()
        # The manifest path places the build in the repository root, whatever the working folder.
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(["cargo", "build", "--release", "--locked", "-p", "ricemath-qmc-capi",
                    "--manifest-path", manifest])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not make {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmqmc" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel has a platform tag."""

    def has_ext_modules(self) -> bool:
        """Report a native part; the wheel is never `-any`."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return the tag with the platform of the build."""
        _python, _abi, platform = super().get_tag()
        return "py3", "none", platform


setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
)
