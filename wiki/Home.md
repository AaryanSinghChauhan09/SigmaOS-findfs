# SigmaOS-findfs

Find a filesystem by label or UUID: blkid_evaluate_tag via dlopen'd libblkid (udev by-* links + cache scan), verbatim token echo, argc!=2 bad-usage gate, util-linux-faithful getopt diagnostics (util-linux findfs port)

## Overview

`SigmaOS-findfs` — Find a filesystem by label or UUID: blkid_evaluate_tag via dlopen'd libblkid (udev by-* links + cache scan), verbatim token echo, argc!=2 bad-usage gate, util-linux-faithful getopt diagnostics (util-linux findfs port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
