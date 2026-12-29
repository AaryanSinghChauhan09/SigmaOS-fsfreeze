# SigmaOS-SigmaOS-fsfreeze

`fsfreeze` — suspend access to a filesystem.
Faithful port of util-linux `sys-utils/fsfreeze.c` (v2.41.3).

## Usage

```
fsfreeze [options] <mountpoint>

 -f, --freeze      freeze the filesystem
 -u, --unfreeze    unfreeze the filesystem
 -h, --help        display this help
 -V, --version     display version
```

Opens the mountpoint read-only, verifies it is a directory, then
issues the `FIFREEZE`/`FITHAW` ioctl (requires `CAP_SYS_ADMIN`).

## Fidelity

Byte-identical vs the reference implementation, verified by a
differential harness covering option exclusivity, operand-count
validation, open/stat/type errors, ioctl EPERM paths, getopt
permutation and `POSIXLY_CORRECT`, and `/dev/full` handling.
