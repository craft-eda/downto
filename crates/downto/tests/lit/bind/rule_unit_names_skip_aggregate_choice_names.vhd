-- A simple name used as a choice of an aggregate may be a record element
-- name (LRM 9.3.3.2), which denotes no design unit. So the choice `q` in p
-- does not make p name work.q, which `use work.all` makes visible, and
-- work.q naming p is no cycle (LRM 13.5): `c` in q resolves.
-- RUN: downto bind q.vhd p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK: 132..133 q -> deferred(choice)
-- CHECK: work.q package q.vhd
-- CHECK: 71..72 c -> work.p.c@constant
-- CHECK-NOT: error
-- FILE: q.vhd
use work.p.all;
package q is
  constant x : integer := 1;
  alias y is c;
end package;
-- FILE: p.vhd
use work.all;
package p is
  constant c : integer := 3;
  type rec is record
    q : integer;
  end record;
  constant k1 : rec := (q => 1);
end package;
