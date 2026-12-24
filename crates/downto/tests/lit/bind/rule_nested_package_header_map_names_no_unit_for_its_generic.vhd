-- In the header generic map of nested package n, a names n's own generic
-- (LRM 4.7, 12.2), not the library unit a that use work.all would make
-- visible in the enclosing region, so p names no unit a and package a,
-- which names p, is on no cycle with it (LRM 13.5): a resolves p.c. GHDL
-- 6.1.0 accepts the design; NVC 1.23.1 rejects m => a.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: work.a package t.vhd
-- CHECK: 199..200 c -> work.p.c@constant
-- CHECK: 131..132 a -> work.p.n.a@generic
-- CHECK-NOT: error
-- FILE: t.vhd
use work.all;
package p is
  constant c : integer := 1;
  package n is
    generic (a, m : integer);
    generic map (a => 1, m => a);
  end package n;
end package;
package a is
  alias pc is work.p.c;
end package;
