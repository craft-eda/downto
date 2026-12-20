-- 1.0 * 2 is a universal real expression, not a literal, so it does not
-- convert to REAL, and 2 does not convert to REAL either (LRM 9.3.6); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0302]
-- FILE: t.vhd
package p is
  constant c : real := 1.0 * 2;
end;
