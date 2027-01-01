# SigmaOS-fsfreeze

Suspend access to a filesystem via FIFREEZE/FITHAW ioctls (util-linux fsfreeze port)

**Status:** implemented · GPL-3.0-or-later

## Component Contract

- **Provides:** `fsfreeze`
- **Depends on:** none declared

## Overview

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

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-fsfreeze)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
