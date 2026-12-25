-- The formal b is an instance of the package h of the instance that a denotes.
-- The h of another instance is a different package (LRM 4.9, 6.5.7.2), so its
-- instance is no actual of b.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   e: work.sub(x)
-- CHECK-NEXT:     generic a : ?
-- CHECK-NEXT:     generic b : ?
-- CHECK-NEXT: t.vhd:524..533: error[DT0350]: i is not an instance of the package of generic b (LRM 6.5.7.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  generic (g : integer);
  package h is
    generic (k : integer);
  end package;
  package i is new h generic map (k => 7);
end package;
package p1 is new work.p generic map (g => 1);
package p2 is new work.p generic map (g => 1);
entity sub is
  generic (package a is new work.p generic map (<>); package b is new a.h generic map (<>));
end entity;
architecture x of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  e : entity work.sub generic map (a => work.p1, b => work.p2.i);
end architecture;
