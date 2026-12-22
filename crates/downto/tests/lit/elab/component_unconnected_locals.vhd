-- A local generic or port of a component whose bound entity has no formal of
-- that kind is left unconnected: the binding then has no default map aspect
-- of that kind, so no formal of the local's name is required (LRM 7.3.3).
-- Each is the warning DT0446, and the design elaborates.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:   u2: work.bare(a) [component bare]
-- CHECK-NEXT: t.vhd:271..278: warning[DT0446]: local generic unused of component leaf is left unconnected: entity work.leaf has no formal generics, so the binding has no default generic map aspect (LRM 7.3.3) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:364..367: warning[DT0446]: local port x of component bare is left unconnected: entity work.bare has no formal ports, so the binding has no default port map aspect (LRM 7.3.3) (in instance :top:u2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (o : out bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity bare is
end entity;
architecture a of bare is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (unused : integer := 0);
    port (o : out bit);
  end component;
  component bare is
    port (x : in bit);
  end component;
  signal s : bit;
begin
  u1 : leaf port map (o => s);
  u2 : bare port map (x => s);
end architecture;
