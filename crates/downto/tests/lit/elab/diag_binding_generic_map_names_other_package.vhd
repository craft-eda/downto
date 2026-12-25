-- The generic map of a binding indication gives the generic package of the
-- bound entity its actual, through which the type of the port is seen: that of
-- the local for i1 and another for i2 (LRM 6.5.5, 7.3.2, 7.3.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal s : t
-- CHECK-NEXT:   u1: work.leaf(a) [component c1]
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     port x : in t
-- CHECK-NEXT:   u2: not elaborated
-- CHECK-NEXT: t.vhd:614..623: error[DT0443]: local port x of component c2 is of type t, and port x of entity work.leaf of type t, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:u2)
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
entity leaf is
  generic (package q is new work.g generic map (<>));
  port (x : in q.t);
end entity;
architecture a of leaf is begin end architecture;
entity top is end entity;
architecture a of top is
  component c1 is port (x : in work.i1.t); end component;
  component c2 is port (x : in work.i1.t); end component;
  signal s : work.i1.t;
  for u1 : c1 use entity work.leaf generic map (q => work.i1);
  for u2 : c2 use entity work.leaf generic map (q => work.i2);
begin
  u1 : c1 port map (x => s);
  u2 : c2 port map (x => s);
end architecture;
