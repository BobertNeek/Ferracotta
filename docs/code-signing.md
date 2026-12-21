# Code signing policy

The [0.1.0 Windows download](https://github.com/BobertNeek/Ferracotta/releases/tag/v0.1.0) is unsigned. Its `SHA256SUMS` file lets you check the download against the release files. A checksum alone cannot identify the publisher.

## Windows releases

Ferracotta is seeking free Windows signing through the [SignPath Foundation](https://signpath.org/). If approved, only releases signed through the program will carry this credit.

> Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

[BobertNeek](https://github.com/BobertNeek) is the maintainer, committer, reviewer and signing approver. Contributions from other authors require review. Each signing request requires manual approval of the release commit and its [GitHub Actions build](../.github/workflows/desktop.yml).

Only Ferracotta's own Windows binaries, `Ferracotta Studio.exe` and `Tools/ferracotta.exe`, are in scope. A signed release must identify the signer in its release notes and pass signature verification on both executables before distribution.

## Privacy

Ferracotta Studio and the command-line tools work locally. They collect no usage analytics and do not send data to other systems unless you explicitly request it. Model conversion can run a local copy of Blender.

PNG creature cards can contain editable geometry and metadata. Check their contents before sharing them. See [file handling](../SECURITY.md#handling-files) and [library locations](studio.md#library-and-appearance).
