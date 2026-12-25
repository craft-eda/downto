-- The type of a port of a component is seen through the generic package of the
-- design entity around it. It is that of the port of leaf where the actual is
-- i1 and another where it is i2 (LRM 4.9, 6.5.5, 7.3.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   s1: work.sub(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     signal s : t
-- CHECK-NEXT:     u: work.leaf(a) [component leaf]
-- CHECK-NEXT:       port x : in t
-- CHECK-NEXT:   s2: work.sub(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     signal s : t
-- CHECK-NEXT:     u: not elaborated
-- CHECK-NEXT: t.vhd:560..563: error[DT0443]: local port x of component leaf is of type t, and port x of entity work.leaf of type t, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:s2:u)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (n : natural);
  type t is (lo, hi);
  constant w : natural := n;
  function f return natural;
end package;
package body g is
  function f return natural is begin return n; end function;
end package body;
package i1 is new work.g generic map (n => 3);
package i2 is new work.g generic map (n => 3);
entity leaf is port (x : in work.i1.t); end entity;
architecture a of leaf is begin end architecture;
entity sub is generic (package p is new work.g generic map (<>)); end entity;
architecture a of sub is
  component leaf is port (x : in p.t); end component;
  signal s : p.t;
begin
  u : leaf port map (x => s);
end architecture;
entity top is end entity;
architecture a of top is
begin
  s1 : entity work.sub generic map (p => work.i1);
  s2 : entity work.sub generic map (p => work.i2);
end architecture;
