-- An instance named by an alias is an instance of the component the alias
-- denotes (LRM 6.6.1). Its default binding is to the entity of the
-- component's simple name, not of the alias's (LRM 7.3.3): alias other is
-- also the name of an entity, and u1 is bound to leaf. A configuration
-- specification (LRM 7.3.1) and a component configuration (LRM 3.4.3) apply
-- to the instances of the component by any of its names.
-- RUN: downto elab --top work.c t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration c]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: work.leaf(one) [component leaf]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   u2: work.other(x) [component leaf]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   u3: work.other(x) [component leaf]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:   u4: work.other(x) [component leaf]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture one of leaf is
begin
end architecture;
entity other is
  port (d : in bit);
end entity;
architecture x of other is
begin
end architecture;
package pk is
  component leaf is
    port (d : in bit);
  end component;
  alias other is leaf;
end package;
use work.leaf;
use work.pk.other;
entity top is
end entity;
architecture rtl of top is
  alias again is other;
  signal s : bit;
  for u2 : again use entity work.other(x);
  for u3 : work.pk.leaf use entity work.other(x);
begin
  u1 : other port map (d => s);
  u2 : work.pk.leaf port map (d => s);
  u3 : again port map (d => s);
  u4 : component again port map (d => s);
end architecture;
configuration c of top is
  for rtl
    for u4 : work.pk.other use entity work.other(x);
    end for;
  end for;
end configuration;
