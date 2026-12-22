-- An architecture name analysed twice names no single design entity. The
-- unit index reports the duplicate (DT0201), and an instance naming it adds
-- no second report; it is left unelaborated. An instance naming no
-- architecture chooses among the others, so with one left it takes that one
-- (u_default) without DT0431.
-- RUN: not downto elab --top work.top t.vhd b.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u_named: not elaborated
-- CHECK-NEXT:   u_other: work.leaf(a)
-- CHECK-NEXT:   u_default: work.leaf(a)
-- CHECK-NEXT: b.vhd:13..14: error[DT0201]: duplicate design unit work.leaf(b)
-- CHECK-NEXT: t.vhd:90..91: note: also declared here
-- CHECK-NEXT: t.vhd:90..91: error[DT0201]: duplicate design unit work.leaf(b)
-- CHECK-NEXT: b.vhd:13..14: note: also declared here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u_named : entity work.leaf(b);
  u_other : entity work.leaf(a);
  u_default : entity work.leaf;
end architecture;
-- FILE: b.vhd
architecture b of leaf is
begin
end architecture;
