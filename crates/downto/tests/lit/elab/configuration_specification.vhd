-- A configuration specification in the declarative part that holds the
-- instances binds those it names, by label, all or others, the latter
-- those no earlier specification names (LRM 7.3.1, 14.4.3.3): to an
-- entity and architecture, with its own maps whose actuals name the
-- component's locals; to nothing (open), leaving the instance unbound; or
-- through a configuration, to the entity and architecture it configures
-- (LRM 7.3.2.2). An instance whose binding has no map takes the default
-- maps (LRM 7.3.3).
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   signal r : bit
-- CHECK-NEXT:   u0: work.leaf(b) [component leaf]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   u1: work.other(x) [component leaf]
-- CHECK-NEXT:     generic size : positive = 5
-- CHECK-NEXT:     port din : in bit
-- CHECK-NEXT:     port dout : out bit
-- CHECK-NEXT:   u2: work.other(x) [component leaf]
-- CHECK-NEXT:     generic size : positive = 2
-- CHECK-NEXT:     port din : in bit
-- CHECK-NEXT:     port dout : out bit
-- CHECK-NEXT:   u3: unbound [component leaf]
-- CHECK-NEXT:   u4: work.leaf(a) [component leaf] [configuration leaf_cfg]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   u5: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 2
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port q : out bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 1);
  port (d : in bit; q : out bit);
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity other is
  generic (size : positive := 1);
  port (din : in bit; dout : out bit);
end entity;
architecture x of other is
begin
end architecture;
configuration leaf_cfg of leaf is
  for a
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (w : positive := 2);
    port (d : in bit; q : out bit);
  end component;
  signal s, r : bit;
  for u0 : leaf use entity work.leaf(b);
  for u1, u2 : leaf use entity work.other(x)
    generic map (size => w) port map (din => d, dout => q);
  for u3 : leaf use open;
  for u4 : leaf use configuration work.leaf_cfg;
  for others : leaf use entity work.leaf(a);
begin
  u0 : leaf port map (d => s, q => r);
  u1 : leaf generic map (w => 5) port map (d => s, q => open);
  u2 : leaf port map (d => s, q => open);
  u3 : leaf port map (d => s, q => open);
  u4 : leaf port map (d => s, q => open);
  u5 : leaf port map (d => s, q => open);
end architecture;
