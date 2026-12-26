-- Library packages whose interface packages name each other cannot be
-- analysed in any order (LRM 13.5). An interface package on such a cycle has
-- no end to follow: of two packages (g2, g3), and of three whose generic maps
-- name the interface package again (h1, h2, h3), where it is the generic of a
-- generic of a design entity.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s1: work.sub(a)
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: generic s : ?
-- CHECK-NEXT: constant k : ?
-- CHECK-NEXT: error[DT0211]: circular dependency: work.g2 -> work.g3 -> work.g2
-- CHECK-NEXT: error[DT0211]: circular dependency: work.h1 -> work.h2 -> work.h3 -> work.h1
-- CHECK-NEXT: error[DT0213]: p is used before its declaration
-- CHECK-NEXT: error[DT0213]: p is used before its declaration
-- CHECK-NEXT: error[DT0213]: p is used before its declaration
-- CHECK-NEXT: error[DT0351]: generic q has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: error[DT0351]: generic p has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package g2 is
  generic (package p is new work.g3 generic map (<>));
  constant c : integer := p.c;
end package;
package g3 is
  generic (package q is new work.g2 generic map (<>));
  constant c : integer := q.c;
end package;
package g4 is
  generic (package q is new work.g2 generic map (<>));
  constant c : integer := q.p.c;
end package;
package h1 is
  generic (package p is new work.h2 generic map (p => p));
  constant c : integer := p.c;
end package;
package h2 is
  generic (package p is new work.h3 generic map (p => p));
  constant c : integer := p.c;
end package;
package h3 is
  generic (package p is new work.h1 generic map (p => p));
  constant c : integer := p.c;
end package;
package h4 is
  generic (package p is new work.h1 generic map (<>));
  constant c : integer := p.p.p.p.c;
end package;
entity sub is
  generic (package r is new work.g4 generic map (<>);
           package s is new work.h4 generic map (<>));
end entity;
architecture a of sub is
  constant k : integer := r.c + s.c;
begin
end architecture;
entity top is end entity;
architecture a of top is
  package l is new work.g4;
  package m is new work.h4;
begin
  s1 : entity work.sub generic map (r => l, s => m);
end architecture;
