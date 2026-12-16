# Releasing Ferriq

Ferriq's Rust crates go to crates.io together, with one shared version set in
the workspace `Cargo.toml`. The Python package (`ferriq-py`) goes to PyPI as
`ferriq`, with its version set in `ferriq-py/pyproject.toml`. It is not
published to crates.io.

## Steps

1. Make sure `main` is green, then move the entries under `[Unreleased]` in
   `CHANGELOG.md` to a new version heading, and set `version` in
   `[workspace.package]` and in the internal dependencies under
   `[workspace.dependencies]` of the root `Cargo.toml` to the new version.
   Set `version` in `ferriq-py/pyproject.toml` to the same version.
   (`ferriq-py/Cargo.toml` takes the workspace version.)
2. Check that everything packages and builds from the packaged sources:

   ```bash
   cargo publish --workspace --exclude ferriq-py --dry-run
   ```

3. Merge that change, then publish from an up-to-date `main`. You need to be
   signed in to crates.io with `cargo login` first. Cargo publishes the crates
   in dependency order:

   ```bash
   cargo publish --workspace --exclude ferriq-py
   ```

4. Tag the release and push the tag:

   ```bash
   git tag -a v0.2.0 -m "Ferriq 0.2.0"
   git push origin v0.2.0
   ```

   The tag starts the "Python wheels" workflow. It builds and tests the
   wheels and the source distribution, checks that the tag matches the
   version in `ferriq-py/pyproject.toml`, and then publishes to PyPI. The
   publish job waits for approval if the `pypi` environment asks for a
   reviewer.

5. Create a GitHub release from the tag, with that version's section of
   `CHANGELOG.md` as its notes.

A published version can't be replaced, only yanked, on crates.io or PyPI,
so double-check step 2's output before step 3.

## One-time PyPI setup

Publishing uses PyPI trusted publishing, so the repository holds no PyPI
token. Before the first release:

1. On pypi.org, under Your account, Publishing, add a pending publisher with
   project name `ferriq`, owner `glanzz`, repository `simq`, workflow
   `wheels.yml` and environment `pypi`.
2. In the GitHub repository settings, under Environments, create an
   environment named `pypi`. Adding yourself as a required reviewer means
   every upload waits for your approval.
3. To rehearse, do the same on test.pypi.org with environment `testpypi`,
   create a `testpypi` environment on GitHub, then run the "Python wheels"
   workflow by hand with "testpypi" chosen. TestPyPI also refuses a version
   it already has, so bump the version for a second rehearsal.
