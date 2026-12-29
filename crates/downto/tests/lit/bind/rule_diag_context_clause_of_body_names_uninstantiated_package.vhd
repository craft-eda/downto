-- A use clause may not have an uninstantiated package as its prefix (LRM
-- 12.4). The context clause of the package's own body is no exception.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  generic (g : integer);
  constant k : integer := g;
end package;
use work.p.k;
package body p is
  constant c : integer := k;
end package body;
