-- The scope of a use clause starts after the clause (LRM 12.4), so one of
-- its names cannot be selected from a package that another of them makes
-- visible, in a context clause as in a declarative part.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0200]: p is not visible in a context clause
-- CHECK-NEXT: error[DT0200]: p is not visible in a context clause
-- CHECK-NEXT: error[DT0206]: p is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant k : integer := 1;
end package;
use work.p, p.nope;
entity n is
end entity;
use work.all, p.k;
entity m is
end entity;
entity o is
  use work.p, p.k;
end entity;
use work.p;
use work.p, p.k;
entity q is
end entity;
