-- Two design entities that instantiate each other, each with an instance of h
-- made of its own generic package, through a component, a block statement and
-- two generic packages (LRM 6.5.7.2, 14.3.3.5). The generic package of the
-- root has no actual, and elaboration ends at the depth limit.
-- RUN: not downto elab --max-depth 2 --top work.ea t.vhd 2>&1 | FileCheck %s
-- CHECK: ea: work.ea(a)
-- CHECK-NEXT:   generic p : ?
-- CHECK-NEXT:   rr: work.eb(a) [component eb]
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic r : ?
-- CHECK-NEXT:       rr: work.ea(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         rr: not elaborated
-- CHECK-NEXT: t.vhd:557..559: error[DT0434]: this instance is at depth 3, deeper than the limit of 2 (in instance :ea:rr:b:rr:rr)
-- CHECK-NEXT: t.vhd:578..580: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:882..884: error[DT0350]: hh is not an instance of the package of generic p (LRM 6.5.7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
end package;
package h is
  generic (package p is new work.g generic map (<>));
end package;
package h2 is
  generic (package p is new work.h generic map (<>));
end package;
entity ea is
  generic (package p is new work.g generic map (<>));
end entity;
entity eb is
  generic (package p is new work.g generic map (<>));
end entity;
architecture a of ea is
  component eb is
    generic (package p is new work.g generic map (<>));
  end component;
  package hh is new work.h generic map (p => p);
begin
  rr : component eb generic map (p => hh);
end architecture;
architecture a of eb is
begin
  b : block is
    generic (package r is new work.g generic map (<>));
    generic map (r => p);
    package h1 is new work.h generic map (p => r);
    package hh is new work.h2 generic map (p => h1);
  begin
    rr : entity work.ea generic map (p => hh);
  end block;
end architecture;
