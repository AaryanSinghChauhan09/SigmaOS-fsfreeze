# STATUS — SigmaOS-SigmaOS-fsfreeze

- **State**: implemented, oracle-verified (util-linux 2.41.3).
- **Differential**: byte-identical stdout+stderr+rc across the full
  option/operand/error matrix.
- **Notable fidelity details**:
  - `err_exclusive_options` fires before the option switch for every
    option char; `-f`/`-u` conflict reports
    `mutually exclusive arguments: --freeze --unfreeze` listing the
    whole group in declaration order.
  - Post-parse order: NOOP action → `neither --freeze or --unfreeze
    specified` (errx, no Try line); missing operand → `no filename
    specified`; extra operands → `unexpected number of arguments` +
    Try line.
  - Output via libc stdio for `close_stdout` write-error parity.
