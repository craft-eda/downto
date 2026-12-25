-- The reason that a component instance has no unit can be in the binding: in
-- a configuration specification (a, c), in the configuration it names (b, e)
-- or in a component configuration (f). A generic that a binding gives no
-- value cites the binding (g) (DS-6, DS-12, LRM 3.4.3, 7.3.2).
-- RUN: not downto design --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic w: error, DT0318 at t.vhd:{{[0-9.]+}}: 'x' is not a literal of type integer
-- CHECK-NEXT: generic w : type 0 = unknown 0 at
-- CHECK-NEXT: port d : in type 1, unresolved at
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: what instance a is bound to: error, DT0219 at t.vhd:{{[0-9.]+}}: nothing is not a formal of entity work.leaf
-- CHECK-NEXT: unknown 1: what instance b is bound to: error, DT0202 at t.vhd:{{[0-9.]+}}: no architecture work.leaf(nope)
-- CHECK-NEXT: unknown 2: what instance c is bound to: error, DT0322 at t.vhd:{{[0-9.]+}}: a configuration specification needs an entity aspect: `use entity`, `use configuration` or `use open` (LRM 7.3.2.1)
-- CHECK-NEXT: unknown 3: what instance e is bound to: error, DT0202 at t.vhd:{{[0-9.]+}}: no architecture work.leaf(nope)
-- CHECK-NEXT: unknown 4: what instance f is bound to: error, DT0206 at t.vhd:{{[0-9.]+}}: no architecture zz of the bound entity work.leaf
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: instance a in block 0: unknown 0 at
-- CHECK-NEXT: instance b in block 0: unknown 1 at
-- CHECK-NEXT: instance c in block 0: unknown 2 at
-- CHECK-NEXT: instance e in block 0: unknown 3 at
-- CHECK-NEXT: instance f in block 0: unknown 4 at
-- CHECK-NEXT: instance g in block 0: unit 0 [component work.top(rtl).leaf] at
-- CHECK-NEXT: port 0 => s
-- FILE: t.vhd
entity leaf is
  generic (
    w : positive := 1);
  port (
    d : in bit);
end entity;
architecture rtl of leaf is
begin
end architecture;
configuration broken of leaf is
  for nope
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (
      w : positive := 1);
    port (
      d : in bit);
  end component;
  signal s : bit;
  for a : leaf use entity work.leaf(rtl) port map (nothing => d);
  for b : leaf use configuration work.broken;
  for c : leaf generic map (w => 5);
begin
  a : leaf port map (d => s);
  b : leaf port map (d => s);
  c : leaf port map (d => s);
  e : configuration work.broken port map (d => s);
  f : leaf port map (d => s);
  g : leaf port map (d => s);
end architecture;
configuration cfg of top is
  for rtl
    for f : leaf
      use entity work.leaf;
      for zz
      end for;
    end for;
    for g : leaf
      use entity work.leaf(rtl) generic map (w => 'x');
    end for;
  end for;
end configuration;
