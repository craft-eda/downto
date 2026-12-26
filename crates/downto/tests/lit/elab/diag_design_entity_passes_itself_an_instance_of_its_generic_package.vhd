-- A design entity that instantiates itself with an instance of h, whose
-- generic is its own generic package, as the actual for that generic. The
-- actual is no instance of g (LRM 6.5.7.2), and the generic denotes none.
-- Elaboration ends at the depth limit: the package of one level is not taken
-- for that of the next, which has the same name (LRM 14.3.3.5).
-- RUN: not downto elab --max-depth 2 --top work.mid t.vhd 2>&1 | FileCheck %s
-- CHECK: mid: work.mid(a)
-- CHECK-NEXT:   generic p : ?
-- CHECK-NEXT:   generic d : integer = 1
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT:   rr: work.mid(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic d : integer = 0
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT:     rr: work.mid(a)
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic d : integer = -1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       rr: not elaborated
-- CHECK-NEXT: t.vhd:354..362: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :mid:rr:rr:rr)
-- CHECK-NEXT: t.vhd:381..383: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
end package;
package h is
  generic (package p is new work.g generic map (<>));
end package;
entity mid is
  generic (package p is new work.g generic map (<>); d : integer := 1);
end entity;
architecture a of mid is
  constant c : natural := p.w;
  package hh is new work.h generic map (p => p);
begin
  rr : entity work.mid generic map (p => hh, d => d - 1);
end architecture;
