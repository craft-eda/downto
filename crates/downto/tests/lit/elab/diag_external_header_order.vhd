-- The header of an instance is elaborated in order: each generic, with its
-- actual or default, before the next, and the generics before the ports
-- (LRM 14.3.2, 14.3.3). A name in the header may denote a generic of the
-- same instance elaborated before it, through the generic map, the port map
-- or a default, but not one after it, nor the generic it is the actual of.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u.g : integer -> :top:u:g
-- CHECK-NEXT:   external constant .top.u2.g1 : integer -> :top:u2:g1
-- CHECK-NEXT:   external constant .top.u4.g2 : integer -> :top:u4:g2
-- CHECK-NEXT:   external constant .top.u5.g1 : integer -> :top:u5:g1
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 5
-- CHECK-NEXT:     port d : in integer
-- CHECK-NEXT:   u2: work.leaf2(a)
-- CHECK-NEXT:     generic g1 : integer = 5
-- CHECK-NEXT:     generic g2 : integer = 5
-- CHECK-NEXT:   u3: work.leaf2(a)
-- CHECK-NEXT:     generic g1 : integer = 6
-- CHECK-NEXT:     generic g2 : integer = 6
-- CHECK-NEXT:     external constant ^.u3.g1 : integer -> :top:u3:g1
-- CHECK-NEXT:   u4: work.leaf2(a)
-- CHECK-NEXT:     generic g1 : ?
-- CHECK-NEXT:     generic g2 : integer = 1
-- CHECK-NEXT:   u5: work.leaf2(a)
-- CHECK-NEXT:     generic g1 : ?
-- CHECK-NEXT:     generic g2 : integer = 1
-- CHECK-NEXT: t.vhd:628..663: error[DT0465]: g2 at :top:u4:g2 is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:719..754: error[DT0465]: g1 at :top:u5:g1 is not yet elaborated where the external name is read during elaboration: the name is in its own declaration (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is generic (g : integer := 3); port (d : in integer := 0); end entity;
architecture a of leaf is begin end architecture;
entity leaf2 is generic (g1 : integer := 3; g2 : integer := << constant ^.u3.g1 : integer >>); end entity;
architecture a of leaf2 is begin end architecture;
entity top is end entity;
architecture rtl of top is
begin
  u : entity work.leaf generic map (g => 5) port map (d => << constant .top.u.g : integer >>);
  u2 : entity work.leaf2 generic map (g1 => 5, g2 => << constant .top.u2.g1 : integer >>);
  u3 : entity work.leaf2 generic map (g1 => 6);
  u4 : entity work.leaf2 generic map (g1 => << constant .top.u4.g2 : integer >>, g2 => 1);
  u5 : entity work.leaf2 generic map (g1 => << constant .top.u5.g1 : integer >>, g2 => 1);
end architecture;
