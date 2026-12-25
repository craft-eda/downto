-- The declarations of the generic packages h and h2, and of the body of h, divide
-- by zero where w is 5. Nothing instantiates them, so elaborating the instances of
-- t does not elaborate these declarations (LRM 14.4.2.9) and is no error: for the
-- library instance li, with a static actual (s) and with a generic (i).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   generic n : natural = 5
-- CHECK-NEXT:   constant c1 : integer = 105
-- CHECK-NEXT:   constant c2 : integer = 105
-- CHECK-NEXT:   constant c3 : integer = 6
-- CHECK-NEXT:   constant c4 : integer = 105
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package t is
  generic (w : integer);
  constant j : integer := w + 100;
  package h is
    generic (v : integer);
    constant z : integer := 10 / (w - 5);
    constant y : integer := v + w;
    constant dz : integer;
    function f return integer;
  end package;
  package pl is
    package h2 is
      generic (v : integer);
      constant z : integer := 10 / (w - 5);
    end package;
    constant m : integer := w + 1;
  end package;
end package;
package body t is
  package body h is
    constant u : integer := 10 / (w - 5);
    constant dz : integer := w + v + 1;
    function f return integer is begin return dz + v; end function;
  end package body;
end package body;
package li is new work.t generic map (w => 5);
entity top is
  generic (n : natural := 5);
end entity;
architecture x of top is
  package s is new work.t generic map (w => 5);
  package i is new work.t generic map (w => n);
  constant c1 : integer := s.j;
  constant c2 : integer := i.j;
  constant c3 : integer := i.pl.m;
  constant c4 : integer := work.li.j;
begin
end architecture;
