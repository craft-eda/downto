-- A library package whose interface package names it depends on itself (LRM
-- 13.5). Elaboration does not follow that interface package where it is the
-- generic of a generic of a design entity (LRM 4.9, 6.5.5).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s1: work.sub(a)
-- CHECK-NEXT: generic r : ?
-- CHECK-NEXT: t.vhd:47..49: error[DT0211]: design unit work.g2 depends on itself
-- CHECK-NEXT: t.vhd:267..267: error[DT0101]: expected 'begin'
-- CHECK-NEXT: t.vhd:411..413: error[DT0206]: l2 is not declared
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package g2 is
  generic (package p is new work.g2 generic map (<>));
end package;
package g3 is
  generic (package q is new work.g2 generic map (<>));
end package;
entity sub is generic (package r is new work.g3 generic map (<>)); end entity;
architecture a of sub is
end architecture;
entity top is generic (n : natural := 3); end entity;
architecture a of top is
  package l3 is new work.g3 generic map (q => l2);
begin
  s1 : entity work.sub generic map (r => l3);
end architecture;
