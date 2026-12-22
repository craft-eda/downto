-- A block configuration nested in a component configuration names an
-- architecture of the entity the instances are bound to, by the binding
-- indication of the component configuration or by the configuration
-- specification that binds them (LRM 3.4.2, 3.4.3). One that names no
-- architecture of that entity is reported once, naming the entity, and
-- the instances are not elaborated.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: not elaborated
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT: t.vhd:447..449: error[DT0206]: no architecture zz of the bound entity work.leaf
-- CHECK-NEXT: t.vhd:506..508: error[DT0206]: no architecture yy of the bound entity work.leaf
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  signal s : bit;
  for u2 : leaf use entity work.leaf;
begin
  u1 : leaf port map (d => s);
  u2 : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for u1 : leaf
      use entity work.leaf;
      for zz
      end for;
    end for;
    for u2 : leaf
      for yy
      end for;
    end for;
  end for;
end configuration;
