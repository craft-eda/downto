-- A generic can be associated by its elements (LRM 6.5.7.1, 6.5.7.2). The
-- generics beside it have the values of their actuals, also for an instance in
-- a subprogram and one through an alias.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NOT: DT
-- CHECK:   constant c1 : integer = 3
-- CHECK-NEXT:   constant c2 : integer = 4
-- CHECK-NEXT:   constant c3 : integer = 5
-- CHECK-NEXT:   constant c4 : integer = 6
-- CHECK-NOT: DT
-- FILE: t.vhd
package g is
  type r is record a, b : integer; end record;
end package;
package h is
  generic (k : integer := 9; v : bit_vector(0 to 1) := "00"; q : work.g.r := (1, 2));
  constant c : integer := k;
end package;
entity top is end entity;
architecture rtl of top is
  alias al is work.h;
  function f1 return integer is
    package x is new work.h generic map (k => 3, v(0) => '1', v(1) => '0');
  begin
    return x.c;
  end function;
  function f2 return integer is
    package x is new al generic map (k => 4, v(0 to 1) => "10", q.a => 5, q.b => 6);
  begin
    return x.c;
  end function;
  package y is new work.h generic map (k => 5, v(0) => '1', v(1) => '0');
  package w is new al generic map (q.b => 7, q.a => 8, k => 6);
  constant c1 : integer := f1;
  constant c2 : integer := f2;
  constant c3 : integer := y.c;
  constant c4 : integer := w.c;
begin
end architecture;
