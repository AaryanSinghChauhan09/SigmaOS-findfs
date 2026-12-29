# SigmaOS-SigmaOS-findfs

Find a filesystem by label or UUID — a faithful Rust port of
util-linux 2.41.3 `findfs(8)`.

## Usage

```
findfs [options] {LABEL,UUID,PARTUUID,PARTLABEL}=<value>
```

- Exactly one argument is required (`argc != 2` → `bad usage`, exit 2)
- Tokens without `=` are echoed verbatim (device paths, `maj:min`)
- `NAME=value` tags resolve through libblkid's
  `blkid_evaluate_tag(3)` — udev `/dev/disk/by-*` links first, then
  the blkid cache scan — via `dlopen`/`dlsym` on `libblkid.so.1`, so
  resolution semantics (including superblock verification) are
  identical to the reference
- Unresolvable tags → `unable to resolve '<tag>'`, exit 1

## Verification

- `cargo test` — 2 lib + 7 CLI tests
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`
- Differential harness vs `/usr/sbin/findfs` (util-linux 2.41.3):
  48 invocations byte-identical on stdout+stderr+exit code — all
  getopt diagnostics (incl. `--=x` ambiguity order), `bad usage` rc 2,
  verbatim token echo, unresolvable-tag rc 1, and live
  `LABEL=`/`UUID=` resolution to real `/dev/*` paths.
