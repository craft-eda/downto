-- The twin of a package naming itself in its context clause: a clause
-- naming another package selects its member.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: m -> work.q.m@constant
-- CHECK: bit -> std.standard.bit@type
-- CHECK: m -> work.q.m@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package q is
  constant m : integer := 0;
end package;
use work.q.m;
package p is
  subtype x is bit;
  alias g is m;
end package;
