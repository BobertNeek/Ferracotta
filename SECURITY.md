# Reporting a security issue

Use [Report a vulnerability](https://github.com/BobertNeek/Ferracotta/security/advisories/new)
to reach the maintainer privately. This covers Studio, the command line,
the three Rust crates, examples and build or release tooling. If the issue
is specific to how another project embeds Ferracotta, use that project's
private reporting channel.

Include the affected version or commit, operating system, enabled features,
expected behavior, impact and a minimal reproduction. Use a synthetic card,
blueprint or model you can share. PNG cards can embed geometry and metadata.
Keep private artwork, tokens, personal paths and sensitive reproduction files
out of public issues.

## Handling files

Only convert models you trust. Studio starts Blender with factory settings
and automatic script execution disabled. Blender still runs with your account's
file access. Keep Blender up to date and use an isolated environment for
unfamiliar models.

Report findings against the latest release or current main branch. Please
include the exact version even when reporting an issue in an older build.
The maintainer can then check which published packages need an update.
