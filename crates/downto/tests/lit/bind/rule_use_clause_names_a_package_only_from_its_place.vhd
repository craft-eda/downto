-- A use clause makes units visible from its place on (LRM 12.3), also in
-- the relation of packages that name each other (LRM 13.5). In p, `q.x`
-- comes before `use work.all`, so `q` is the package nested in work.r and
-- p does not name work.q; work.q names p, which is no cycle, so `c`
-- resolves. NVC 1.23.1 and GHDL 6.1.0 both accept the design.
-- RUN: downto bind r.vhd p.vhd q.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK: 42..43 q -> work.r.q@package
-- CHECK-NEXT: 44..45 x -> work.r.q.x@constant
-- CHECK: work.q package q.vhd
-- CHECK: 71..72 c -> work.p.c@constant
-- CHECK-NOT: error
-- FILE: r.vhd
package r is
  package q is
    constant x : integer := 5;
  end package q;
end package;
-- FILE: p.vhd
use work.r.all;
package p is
  alias a is q.x;
  use work.all;
  constant c : integer := 3;
end package;
-- FILE: q.vhd
use work.p.all;
package q is
  constant x : integer := 1;
  alias y is c;
end package;
