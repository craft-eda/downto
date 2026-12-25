-- The package instance p of a subprogram holds the package instance q, which is
-- elaborated with it (LRM 14.4.2.9, 14.6): a name through both, p.q.k, has its
-- value as p.j has. c = 4 + 1 = 5 and d = 5 + 5 + 100 = 110.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : natural = 5
-- CHECK-NEXT:   constant d : natural = 110
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g0 is
  generic (w : natural);
  constant k : natural := w + 1;
  function get return natural;
end package;
package body g0 is
  function get return natural is begin return k + 100; end function;
end package body;
package gg is
  generic (w : natural);
  package q is new work.g0 generic map (w => w);
  constant j : natural := q.k;
end package;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  function f return natural is
    package p is new work.gg generic map (w => n);
  begin
    return p.q.k;
  end function;
  function g return natural is
    package p is new work.gg generic map (w => n);
  begin
    return p.j + p.q.get;
  end function;
  constant c : natural := f;
  constant d : natural := g;
begin
end architecture;
