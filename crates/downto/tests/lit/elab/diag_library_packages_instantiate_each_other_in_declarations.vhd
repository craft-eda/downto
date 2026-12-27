-- Library packages that instantiate each other in their declarations, one after
-- the other in a ring of three: none can be analysed before the next (LRM
-- 13.5), and what the interface packages are named through is not known.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT: s: work.sub(a)
-- CHECK-NEXT: generic a : ?
-- CHECK-NEXT: t.vhd:67..68: error[DT0211]: circular dependency: work.a -> work.b -> work.c -> work.a
-- CHECK-NEXT: t.vhd:545..554: error[DT0351]: generic ip has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package a is
  generic (k : integer := 1);
  package i is new work.b;
  package m is
    generic (package ip is new i.m generic map (<>));
  end package;
end package;
package b is
  generic (k : integer := 1);
  package i is new work.c;
  package m is
    generic (package ip is new i.m generic map (<>));
  end package;
end package;
package c is
  generic (k : integer := 1);
  package i is new work.a;
  package m is
    generic (package ip is new i.m generic map (<>));
  end package;
end package;
package la is new work.a;
package lm is new work.la.m;
entity sub is
  generic (package a is new work.la.m generic map (<>));
end entity;
architecture a of sub is
begin
end architecture;
entity top is end entity;
architecture x of top is
begin
  s : entity work.sub generic map (work.lm);
end architecture;
