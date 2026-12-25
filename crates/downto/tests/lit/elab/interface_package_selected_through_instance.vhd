-- An interface package selected in an instance denotes its actual (LRM 6.5.5,
-- 8.3, 12.3), so its types are those of the actual, by its own name, through
-- an alias and through a subtype declared in the package.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c0 : integer = 2
-- CHECK-NEXT:   constant c1 : t = xb
-- CHECK-NEXT:   constant c2 : t = xb
-- CHECK-NEXT:   constant c3 : t = xb
-- CHECK-NEXT:   constant c4 : st = xa
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package n is
  generic (g : integer);
  type t is (xa, xb);
  constant c : integer := g;
end package;
package q is
  generic (package p is new work.n generic map (<>));
  alias al is p;
  subtype st is p.t;
end package;
package i is new work.n generic map (g => 2);
package li is new work.q generic map (p => work.i);
entity top is end entity;
architecture a of top is
  package j is new work.q generic map (p => work.i);
  constant c0 : integer := j.p.c;
  constant c1 : j.p.t := work.i.xb;
  constant c2 : work.i.t := j.al.xb;
  constant c3 : work.li.p.t := j.p.xb;
  constant c4 : j.st := work.li.p.xa;
begin
end architecture;
