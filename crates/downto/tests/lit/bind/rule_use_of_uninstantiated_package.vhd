-- The prefix of a selected name in a use clause shall not denote an
-- uninstantiated package outside it (LRM 12.4); only its instances are used.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:93..95: error[DT0215]: an uninstantiated package cannot be named in a use clause
-- CHECK-NOT: error
-- FILE: e.vhd
package gp is
  generic (w : natural);
  constant size : natural := w;
end package;
use work.gp.all;
entity e is
end entity;
