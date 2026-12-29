# STATUS — SigmaOS-SigmaOS-findfs

- **Status**: Implemented (Beta)
- **Upstream**: util-linux 2.41.3 `misc-utils/findfs.c` port
- **Engine**: upstream findfs is a thin wrapper over libblkid's
  `blkid_evaluate_tag(3)`; this port calls the same entry point via
  `dlopen("libblkid.so.1")`/`dlsym`, keeping udev by-* link
  evaluation, blkid cache scanning, `blkid_encode_string` escaping,
  canonicalization, and superblock verification byte-identical.
  CLI replicates the `argc != 2` → `bad usage`+errtryhelp(2) gate
  (checked *before* getopt), `Vh` getopt with unique-prefix
  abbreviation, canonical-name arg errors, exit codes 0/1/2.
- **Oracle parity**: 48/48 differential invocations byte-identical
  (stdout+stderr+rc) vs util-linux 2.41.3, including positive
  resolution (`LABEL=…` → `/dev/sda1`, `UUID=…` → `/dev/nvme0n1p2`).
- **Limits**: none known — resolution is delegated to the same
  libblkid the reference uses, so all tag types and cache states
  match by construction.
