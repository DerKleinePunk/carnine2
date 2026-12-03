# Contributing to Carnine

We love your input! We want to make contributing to Carnine as easy and transparent as possible, whether it's:

- Reporting a bug
- Discussing the current state of the code
- Submitting a fix
- Proposing new features
- Becoming a maintainer

## Branches

Three branches are permanent:

- `main` - the integration point. CI runs on it and the release tags live here.
- `feature/backend` - the Rust backend.
- `feature/frontend` - the Flutter frontend.

The two feature branches are long-lived and belong to the person working on
that half. They are kept level with `main` by merging `main` into them, not by
replacing them, and nothing already pushed to them is rewritten.

**Run the checks after resolving a merge conflict, before you push.** Keeping
one side of a conflicting hunk silently drops what the other side had in the
same hunk. That is how `library_controller.dart` lost two `switch` cases in
September 2026: the resolution looked right, but the enum was no longer matched
exhaustively and the frontend stopped building. `flutter analyze` finds it in
two seconds, CI a minute later.

To check how someone resolved a merge, rebuild it and compare:

```bash
git merge-tree --write-tree <parent1> <parent2>   # prints a tree hash
git diff <that tree> <merge commit>^{tree}        # what the resolution changed
```

## Development Process

We use GitHub to host code, to track issues and feature requests, as well as accept pull requests.

1. Fork the repo and create your branch from `main`, or work on the long-lived
   branch for your half of the project.
2. If you've added code that should be tested, add tests.
3. Ensure the test suite passes.
4. Make sure your code lints.
5. Issue that pull request!

## Continuous Integration

Every push and pull request runs [`.github/workflows/ci.yml`](.github/workflows/ci.yml)
on GitHub-hosted runners. You can run the same checks locally before pushing:

```bash
cd src/backend  && cargo fmt --check && cargo clippy --all-targets && cargo test
cd src/frontend && flutter analyze && flutter test
cd resources/tools/demo && python3 -m unittest test_demo_gps.py
cd resources/tools/sbom && python3 -m unittest test_gen_sbom.py
cd resources/tools/speech && python3 -m unittest test_speech_tools.py
sh resources/tools/deb/tests/md5sums-test.sh
sh resources/config/messe/tests/messe-einrichten-test.sh
sh src/frontend/debian/tests/package-deb-test.sh
```

The workflow additionally builds the backend in release mode on a native arm64
runner, which is the architecture the Raspberry Pi target runs.

CI installs the current Rust `stable`, and clippy gains lints with every
release. Run `rustup update stable` before you trust a local clippy run - an
older toolchain reports a clean tree that CI then rejects.

Two things deliberately stay out of CI: the Debos image build, which needs
privileged podman and KVM, and everything that needs real hardware - the
display panel, the audio sink and USB media. Those are verified on the test Pi.

## Pull Request Process

1. Update the README.md with details of changes to the interface, if applicable.
2. Increase version numbers in any examples files and the README.md to the new version that this Pull Request would represent.
3. Ensure all tests pass and the code builds successfully.
4. If the PR changes the user guide (`docs/bedienung/`), run
   `docs/bedienung/pdf/build.sh` before you open it. CI builds the PDF only on
   `main`, so a page missing from the page list, a link without a target or a
   missing picture would otherwise only show up after the merge.
5. Your PR will be reviewed by maintainers and merged once approved.

## Release Checklist

- Before tagging, check that the pictures in `docs/bedienung/bilder/` still
  match the UI of this version (menu labels, pages, the version number on
  `optionen-system.png`). If they do not, take the set again on the test Pi
  with the release packages and update the user guide in the same release.
  The pictures on the project website (carnine.de, section "CarNine heute"
  on the overview page) are checked and taken again at the same time.
- Set the version in the first line of `docs/bedienung/README.md`
  ("Diese Anleitung gilt ab CarNine …"). The user guide describes only that
  version: no notes in the text on how earlier versions behaved.

### Signed release for the update on the device (#148, from 0.25.0)

Devices update themselves from GitHub releases, on request only. A release
counts for them only when its `SHA256SUMS` is signed with one of the two
release keys (public parts in `src/backend/debian/update-keys/`). Order:

1. Build the packages with `build_pi.sh` as before; set the tag `vX.Y.Z`
   (on Michael's word).
2. `./release_publish.sh X.Y.Z <package-dir> [--with-valhalla] [--with-voice]
   [--notes FILE]` puts backend and frontend (Valhalla and the voice only
   when they changed) with their SBOMs and `SHA256SUMS` on GitHub as a
   **draft**. Devices never see a draft. The notes are shown on the device,
   so keep them short and in German.
3. Michael signs: `./release_sign.sh X.Y.Z` (main key, asks for its
   password). Only when the main key is lost or leaked:
   `./release_sign.sh X.Y.Z --emergency <key on the stick>`, in a release
   whose backend package carries a new main key.
4. Publish the draft: `gh release edit vX.Y.Z --draft=false` (Michael or on
   his word).
5. Images of the version are built from the same package files and get the
   signed release for their update cache: `gh release download vX.Y.Z --dir
   resources/debos/update-release`, then `-t update_release:update-release`
   ([resources/debos/README.md](resources/debos/README.md)). The build stops
   when the release does not match the image's packages.

Secret keys and passwords never go into the repository, an issue, the
release or a message.

## Reporting Bugs

Please use GitHub Issues to report bugs. When filing a bug report, include:

- A quick summary and/or background
- Steps to reproduce
  - Be specific!
  - Give sample code if you can
- What you expected would happen
- What actually happens
- Notes (possibly including why you think this might be happening, or stuff you tried that didn't work)

## Suggesting Enhancements

Use GitHub Discussions or Issues to suggest enhancements. Include:

- Use case description
- Suggested solution
- Alternative solutions you've considered

## Code of Conduct

This project and everyone participating in it is governed by our [Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Questions?

Contact us at software@carnine.de

Thank you for contributing to Carnine!
