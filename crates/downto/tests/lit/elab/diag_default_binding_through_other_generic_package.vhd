-- The type of the port of the component is that of li, and the entity takes it
-- from the generic package that the component instance maps to another
-- instance, so the types differ and the association is an error (LRM 6.5.5,
-- 6.5.7.3, 7.3.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal s : rec
-- CHECK-NEXT:   same: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     port x : in rec
-- CHECK-NEXT:   other: not elaborated
-- CHECK-NEXT: t.vhd:485..496: error[DT0443]: local port x of component leaf is of type rec, and port x of entity work.leaf of type rec, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:other)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  type rec is record a : bit; end record;
end package;
package gi is new work.g generic map (w => 2);
package gj is new work.g generic map (w => 2);
entity leaf is
  generic (package q is new work.g generic map (<>));
  port (x : in q.rec);
end entity;
architecture a of leaf is begin end architecture;
entity top is end entity;
architecture a of top is
  component leaf is
    generic (package q is new work.g generic map (<>));
    port (x : in work.gj.rec);
  end component;
  signal s : work.gj.rec;
begin
  same : leaf generic map (q => work.gj) port map (x => s);
  other : leaf generic map (q => work.gi) port map (x => s);
end architecture;
