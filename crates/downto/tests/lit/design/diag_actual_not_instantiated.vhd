-- A generic package that is given for a package instance is an error, and what
-- it declares is of no design, also through a subtype of the package that has
-- the interface package (DS-12, LRM 4.7, 6.5.5, 6.5.7.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: work.n.t
-- CHECK: unknown [[U:[0-9]+]]: the subtype of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of constant c is of an uninstantiated package, which is not lowered (in work.top(a))
-- CHECK-NOT: = work.n.t
-- CHECK: constant c : unknown [[U]] = 0
-- CHECK: error[DT0350]: n is not a package instance (LRM 6.5.7.2)
-- FILE: t.vhd
package n is
  generic (g : integer);
  type t is (xa, xb);
end package;
package q is
  generic (package p is new work.n generic map (<>));
  subtype st is p.t;
end package;
entity top is
end entity;
architecture a of top is
  package j is new work.q generic map (p => work.n);
  constant c : j.st := j.st'left;
begin
end architecture;
