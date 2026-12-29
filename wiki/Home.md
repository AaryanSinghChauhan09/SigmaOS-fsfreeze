# SigmaOS-fsfreeze

fsfreeze(8)-compatible filesystem suspend/resume: FIFREEZE/FITHAW ioctls on read-only dir fd, open/fstat/S_ISDIR sequence, err_exclusive_options {f,u} group, permuting getopt_long + POSIXLY_CORRECT, libc-stdio + non-panicking stderr /dev/full parity (util-linux fsfreeze port)

## Overview

`SigmaOS-fsfreeze` — fsfreeze(8)-compatible filesystem suspend/resume: FIFREEZE/FITHAW ioctls on read-only dir fd, open/fstat/S_ISDIR sequence, err_exclusive_options {f,u} group, permuting getopt_long + POSIXLY_CORRECT, libc-stdio + non-panicking stderr /dev/full parity (util-linux fsfreeze port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
