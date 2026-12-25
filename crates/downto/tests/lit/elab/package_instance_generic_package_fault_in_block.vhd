-- As package_instance_generic_package_fault, with t declared in the architecture,
-- and with generic packages that no instantiation names declared in the
-- architecture and in a subprogram, which hold package instances with a faulty
-- actual (LRM 14.4.2.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(x)
-- CHECK-NEXT:   generic n : natural = 5
-- CHECK-NEXT:   constant c1 : integer = 105
-- CHECK-NEXT:   constant c2 : integer = 105
-- CHECK-NEXT:   constant c3 : integer = 106
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural := 5);
end entity;
architecture x of top is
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
  package s is new t generic map (w => 5);
  package i is new t generic map (w => n);
  constant c1 : integer := s.j;
  constant c2 : integer := i.j;
  function f(a : integer) return integer is
    package h is
      generic (v : integer);
      constant z : integer := 10 / (n - 5);
      package q is new t generic map (w => 10 / (n - 5));
    end package;
    package i is new t generic map (w => n);
  begin
    return a + i.j;
  end function;
  constant c3 : integer := f(1);
  package h is
    generic (v : integer);
    constant z : integer := 10 / (n - 5);
    package q is new t generic map (w => 10 / (n - 5));
  end package;
begin
end architecture;
