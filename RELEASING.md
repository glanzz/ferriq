# Releasing Ferriq

Ferriq's Rust crates go to crates.io together, with one shared version set in
the workspace `Cargo.toml`. The Python bindings (`ferriq-py`) are not published
to crates.io.

## Steps

1. Make sure `main` is green, then move the entries under `[Unreleased]` in
   `CHANGELOG.md` to a new version heading, and set `version` in
   `[workspace.package]` and in the internal dependencies under
   `[workspace.dependencies]` of the root `Cargo.toml` to the new version.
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
   git tag -a v0.1.0 -m "Ferriq 0.1.0"
   git push origin v0.1.0
   ```

5. Create a GitHub release from the tag, with that version's section of
   `CHANGELOG.md` as its notes.

A published version can't be replaced, only yanked, so double-check step 2's
output before step 3.
