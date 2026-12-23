-- The binding indication of a component configuration for an instance a
-- configuration specification binds already is incremental (LRM 7.3.2.1):
-- its generic map rebinds generics, by position or by name, and its port
-- map binds ports the primary binding leaves open; an entity aspect in it
-- names the same entity and architecture. One for an instance bound to
-- open completes that deferred binding (7.3.2.2). A configuration as the
-- entity aspect, of a specification, a component configuration or a
-- configuration instance, binds the entity and architecture it configures,
-- under its block configuration.
-- RUN: downto elab --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal x : bit
-- CHECK-NEXT:   signal y : bit
-- CHECK-NEXT:   signal z : bit
-- CHECK-NEXT:   l1: work.gate(behavior) [component gate]
-- CHECK-NEXT:     generic d1 : natural = 3
-- CHECK-NEXT:     generic d2 : natural = 1
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:   l2: work.gate(behavior) [component gate]
-- CHECK-NEXT:     generic d1 : natural = 3
-- CHECK-NEXT:     generic d2 : natural = 1
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:   l3: work.gate(other) [component gate]
-- CHECK-NEXT:     generic d1 : natural = 3
-- CHECK-NEXT:     generic d2 : natural = 3
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:   l4: work.gate(other) [component gate] [configuration gate_cfg]
-- CHECK-NEXT:     generic d1 : natural = 1
-- CHECK-NEXT:     generic d2 : natural = 3
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:   l5: work.gate(other) [component gate] [configuration gate_cfg]
-- CHECK-NEXT:     generic d1 : natural = 2
-- CHECK-NEXT:     generic d2 : natural = 3
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:   l6: work.gate(other) [configuration gate_cfg]
-- CHECK-NEXT:     generic d1 : natural = 5
-- CHECK-NEXT:     generic d2 : natural = 4
-- CHECK-NEXT:     port i1 : in bit
-- CHECK-NEXT:     port i2 : in bit
-- CHECK-NEXT:     port o : out bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity gate is
  generic (d1, d2 : natural := 4);
  port (i1, i2 : in bit; o : out bit);
end entity;
architecture behavior of gate is
begin
end architecture;
architecture other of gate is
begin
end architecture;
configuration gate_cfg of gate is
  for other
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component gate is
    generic (d1 : natural := 1; d2 : natural := 2; d3 : natural := 3);
    port (i1, i2 : in bit; o : out bit);
  end component;
  signal x, y, z : bit;
  for l1 : gate use entity work.gate(behavior)
    generic map (d1, d2) port map (i1 => i1, i2 => i2, o => o);
  for l2 : gate use entity work.gate(behavior)
    generic map (d1, d1) port map (i1, open, o);
  for l3 : gate use open;
  for l4 : gate use configuration work.gate_cfg generic map (d1, d2);
begin
  l1 : gate port map (x, y, z);
  l2 : gate port map (x, y, open);
  l3 : gate port map (x, y, open);
  l4 : gate port map (x, y, open);
  l5 : gate port map (x, y, open);
  l6 : configuration work.gate_cfg generic map (d1 => 5) port map (x, y, open);
end architecture;
configuration cfg of top is
  for rtl
    for l1 : gate
      generic map (d3, d1);
    end for;
    for l2 : gate
      use entity work.gate(behavior)
      generic map (d1 => d3) port map (i2 => i2);
    end for;
    for l3 : gate
      use entity work.gate(other) generic map (d3, d3);
    end for;
    for l4 : gate
      use configuration work.gate_cfg generic map (d2 => d3);
    end for;
    for l5 : gate
      use configuration work.gate_cfg generic map (d2, d3);
    end for;
  end for;
end configuration;
