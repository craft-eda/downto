-- The instances j1 and j2 have equal values, but their types differ (LRM 4.9):
-- the port of leaf, of a type of r, matches that of c, of a type of q, where
-- both are associated with the same instance (LRM 6.5.5, 7.3.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic m : natural = 3
-- CHECK-NEXT:   s1: work.outer(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     generic r : ?
-- CHECK-NEXT:     m: work.mid(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       generic r : ?
-- CHECK-NEXT:       signal s : t
-- CHECK-NEXT:       u: work.leaf(a) [component c]
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         port x : in t
-- CHECK-NEXT:   s2: work.outer(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     generic r : ?
-- CHECK-NEXT:     m: work.mid(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       generic r : ?
-- CHECK-NEXT:       signal s : t
-- CHECK-NEXT:       u: not elaborated
-- CHECK-NEXT:   s3: work.outer(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     generic r : ?
-- CHECK-NEXT:     m: work.mid(a)
-- CHECK-NEXT:       generic q : ?
-- CHECK-NEXT:       generic r : ?
-- CHECK-NEXT:       signal s : t
-- CHECK-NEXT:       u: work.leaf(a) [component c]
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         port x : in t
-- CHECK-NEXT: t.vhd:651..654: error[DT0443]: local port x of component c is of type t, and port x of entity work.leaf of type t, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:s2:m:u)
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
  generic (package p is new work.g generic map (<>));
  port (x : in p.t);
end entity;
architecture a of leaf is begin end architecture;
entity mid is
  generic (package q is new work.g generic map (<>); package r is new work.g generic map (<>));
end entity;
architecture a of mid is
  component c is port (x : in q.t); end component;
  signal s : q.t;
  for u : c use entity work.leaf generic map (p => r);
begin
  u : c port map (x => s);
end architecture;
entity outer is
  generic (package q is new work.g generic map (<>); package r is new work.g generic map (<>));
end entity;
architecture a of outer is
begin
  m : entity work.mid generic map (q => q, r => r);
end architecture;
entity top is generic (m : natural := 3); end entity;
architecture a of top is
  package j1 is new work.g generic map (n => m);
  package j2 is new work.g generic map (n => m);
begin
  s1 : entity work.outer generic map (q => j1, r => j1);
  s2 : entity work.outer generic map (q => j1, r => j2);
  s3 : entity work.outer generic map (q => j2, r => j2);
end architecture;
