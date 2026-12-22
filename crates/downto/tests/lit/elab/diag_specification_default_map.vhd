-- A binding indication without a port or generic map takes the default
-- one, with its checks (LRM 7.3.3): a local without a formal is DT0442. A
-- specification for all instances of a component with the entity aspect
-- open leaves each of them unbound.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u0: not elaborated
-- CHECK-NEXT:   u1: unbound [component other]
-- CHECK-NEXT: t.vhd:204..207: error[DT0442]: entity work.leaf has no port extra, so the default map aspect cannot associate local port extra of component leaf (LRM 7.3.3) (in instance :top:u0)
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
    port (d : in bit; extra : in bit);
  end component;
  component other is
    port (d : in bit);
  end component;
  signal s : bit;
  for u0 : leaf use entity work.leaf(a);
  for all : other use open;
begin
  u0 : leaf port map (d => s, extra => s);
  u1 : other port map (d => s);
end architecture;
