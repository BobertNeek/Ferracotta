# Code signing policy

Both Windows executables in [0.2.0](https://github.com/BobertNeek/Ferracotta/releases/tag/v0.2.0) are unsigned. The [0.1.0 download](https://github.com/BobertNeek/Ferracotta/releases/tag/v0.1.0) is also unsigned. Use the checksums for [0.2.0](https://github.com/BobertNeek/Ferracotta/releases/download/v0.2.0/SHA256SUMS) or [0.1.0](https://github.com/BobertNeek/Ferracotta/releases/download/v0.1.0/SHA256SUMS) to verify the matching archive. A checksum alone cannot identify the publisher.

## Windows releases

[BobertNeek](https://github.com/BobertNeek) is the maintainer, committer, reviewer and signing approver. Contributions from other authors require review. Each signing request requires manual approval of the release commit and its [GitHub Actions build](../.github/workflows/desktop.yml).

Only Ferracotta's own Windows binaries, `Ferracotta Studio.exe` and `Tools/ferracotta.exe`, are in scope. A signed release must identify the signer in its release notes and pass signature verification on both executables before distribution.

## Privacy

Ferracotta Studio and the command-line tools work locally. They collect no usage analytics and do not send data to other systems unless you explicitly request it. Model conversion can run a local copy of Blender.

PNG creature cards can contain editable geometry and metadata. Check their contents before sharing them. See [file handling](../SECURITY.md#handling-files) and [library locations](studio.md#library-and-appearance).
