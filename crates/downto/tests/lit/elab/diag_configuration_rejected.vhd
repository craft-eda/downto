-- Nothing is elaborated through a configuration declaration that analysis
-- rejected: one whose block configuration names an architecture its entity
-- does not have (LRM 3.4.2, 13.5), or one that depends on itself (13.5).
-- The fault is reported once, at the defect, and not again at each
-- instance bound through it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u: not elaborated
-- CHECK-NEXT:   k: not elaborated
-- CHECK-NEXT:   r: not elaborated
-- CHECK-NEXT: t.vhd:132..136: error[DT0202]: no architecture work.leaf(nope)
-- CHECK-NEXT: t.vhd:448..450: error[DT0211]: design unit work.rc depends on itself
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
configuration lc of leaf is
  for nope
  end for;
end configuration;
entity e is
  port (d : in bit);
end entity;
architecture a of e is
  component c is
    port (d : in bit);
  end component;
begin
  u : c port map (d => d);
  v : c port map (d => d);
end architecture;
configuration rc of e is
  for a
    for all : c
      use configuration work.rc;
    end for;
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  signal s : bit;
  for u : leaf use configuration work.lc;
begin
  u : leaf port map (d => s);
  k : configuration work.lc port map (d => s);
  r : configuration work.rc port map (d => s);
end architecture;
