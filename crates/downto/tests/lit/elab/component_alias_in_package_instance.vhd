-- An alias of a component in an instance of a generic package denotes the
-- component of that instance (LRM 4.9, 6.6.1), directly and through another
-- alias: its ports have the types of the instance, and a configuration
-- specification that names the component of one instance binds the
-- instances of it named through the alias (LRM 7.3.1).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal b : bit
-- CHECK-NEXT:   signal i : integer
-- CHECK-NEXT:   u1: work.leaf(rtl) [component leaf]
-- CHECK-NEXT:     port x : in bit
-- CHECK-NEXT:   u2: work.leaf(rtl) [component leaf]
-- CHECK-NEXT:     port x : in bit
-- CHECK-NEXT:   u3: work.leaf(rtl) [component leaf]
-- CHECK-NEXT:     port x : in bit
-- CHECK-NEXT:   u4: unbound [component leaf]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (x : in bit := '0');
end entity;
architecture rtl of leaf is
begin
end architecture;
package gp is
  generic (type t);
  component leaf is
    port (x : in t);
  end component;
  alias other is leaf;
  alias again is other;
end package;
package ib is new work.gp generic map (t => bit);
package ii is new work.gp generic map (t => integer);
entity top is
end entity;
architecture a of top is
  signal b : bit;
  signal i : integer;
  for u1 : work.ib.leaf use entity work.leaf(rtl);
  for u2 : work.ib.again use entity work.leaf(rtl);
  for u4 : work.ii.leaf use open;
begin
  u1 : work.ib.other port map (x => b);
  u2 : work.ib.leaf port map (x => b);
  u3 : component work.ib.again port map (b);
  u4 : work.ii.other port map (x => i);
end architecture;
