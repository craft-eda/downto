-- A root that analysis rejects gives a design without units, and the
-- diagnostics say why (DS-2, LRM 3.4, 14.2).
-- RUN: not downto design --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 2
-- CHECK-NEXT: top: not elaborated
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0202]: no architecture work.leaf(nope)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
configuration cfg of leaf is
  for nope
  end for;
end configuration;
