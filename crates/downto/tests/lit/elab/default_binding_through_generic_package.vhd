-- A component and an entity each with a port of a type of their own generic
-- package are bound by default when both generic packages denote the same
-- instance (LRM 6.5.5, 7.3.3): the types are then one type.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   m: work.mid(a)
-- CHECK-NEXT:     generic gp : ?
-- CHECK-NEXT:     signal s : rec
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       port x : in rec
-- CHECK-NEXT:     v: work.leaf(a) [component c2]
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       port x : in rec
-- CHECK-NEXT:   k: work.mid(a)
-- CHECK-NEXT:     generic gp : ?
-- CHECK-NEXT:     signal s : rec
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       port x : in rec
-- CHECK-NEXT:     v: work.leaf(a) [component c2]
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       port x : in rec
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  type rec is record a : bit; end record;
end package;
package gi is new work.g generic map (w => 2);
entity leaf is
  generic (package q is new work.g generic map (<>));
  port (x : in q.rec);
end entity;
architecture a of leaf is begin end architecture;
entity mid is
  generic (package gp is new work.g generic map (<>));
end entity;
architecture a of mid is
  component leaf is
    generic (package q is new work.g generic map (<>));
    port (x : in q.rec);
  end component;
  component c2 is
    port (x : in gp.rec);
  end component;
  signal s : gp.rec;
  for v : c2 use entity work.leaf generic map (q => gp);
begin
  u : leaf generic map (q => gp) port map (x => s);
  v : c2 port map (x => s);
end architecture;
entity top is generic (n : natural := 3); end entity;
architecture a of top is
  package li is new work.g generic map (w => n);
begin
  m : entity work.mid generic map (gp => work.gi);
  k : entity work.mid generic map (gp => li);
end architecture;
