-- No value of the package instance i waits for the hierarchy, but the function
-- of n, which it holds, calls one of the package that q is associated with: h
-- = f + 1 = 5 with m = 4, and 4 with i1 (LRM 6.5.5, 14.4.2.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic m : natural = 4
-- CHECK-NEXT:   s1: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant c : natural = 5
-- CHECK-NEXT:   s2: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant c : natural = 4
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
package k is
  generic (package p is new work.g generic map (<>));
  function h return natural;
end package;
package body k is
  function h return natural is begin return p.f + 1; end function;
end package body;
entity sub is generic (package q is new work.g generic map (<>)); end entity;
architecture a of sub is
  package o is
    generic (z : natural);
    package n is new work.k generic map (p => q);
  end package;
  package i is new o generic map (z => 1);
  constant c : natural := i.n.h;
begin end architecture;
entity top is generic (m : natural := 4); end entity;
architecture a of top is
  package l is new work.g generic map (n => m);
begin
  s1 : entity work.sub generic map (q => l);
  s2 : entity work.sub generic map (q => work.i1);
end architecture;
