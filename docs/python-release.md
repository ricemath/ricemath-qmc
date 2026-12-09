# Releasing pyrmathqmc to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in
the root `Cargo.toml`, and the gate fails when they differ. The first PyPI release is `0.1.1`, and its
tag is `py-v0.1.1`.

## Release steps

1. Set `version` in `python/pyproject.toml` to the crate version (for example `0.1.1`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`).
4. The `publish` job checks that the version of `python/pyproject.toml` equals the tag without `py-v`,
   then uploads the wheels in `dist/` with `pypa/gh-action-pypi-publish`.

The Rust tag `v*` does not start this workflow.

## Trusted publisher (set up once, before the first tag)

On PyPI, add a trusted publisher to the project `pyrmathqmc` with these fields:

- PyPI project: `pyrmathqmc`
- Owner: `ricemath`
- Repository: `ricemath-qmc`
- Workflow: `wheels.yml`
- Environment: `pypi`
