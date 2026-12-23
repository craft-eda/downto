-- The use clauses of a context declaration name the units that are visible
-- where the context declaration itself is analysed: in lib2.c, `q` is
-- lib2.q, whatever the use clauses of a unit referencing lib2.c make
-- visible before the reference. So p does not name work.q, and work.q
-- naming p is no cycle (LRM 13.5): `c` resolves. NVC 1.23.1 and GHDL 6.1.0
-- both accept the design.
-- RUN: downto bind lib2=lq.vhd lib2=c.vhd p.vhd wq.vhd 2>&1 | FileCheck %s
-- CHECK: lib2.c context c.vhd
-- CHECK: 51..52 q -> lib2.q@package
-- CHECK: work.p package p.vhd
-- CHECK: 83..84 z -> lib2.q.z@constant
-- CHECK: work.q package wq.vhd
-- CHECK: 71..72 c -> work.p.c@constant
-- CHECK-NOT: error
-- FILE: lq.vhd
package q is
  constant z : integer := 7;
end package;
-- FILE: c.vhd
context c is
  library lib2;
  use lib2.all;
  use q.all;
end context;
-- FILE: p.vhd
library lib2;
use work.all;
context lib2.c;
package p is
  constant c : integer := z;
end package;
-- FILE: wq.vhd
use work.p.all;
package q is
  constant x : integer := 1;
  alias y is c;
end package;
