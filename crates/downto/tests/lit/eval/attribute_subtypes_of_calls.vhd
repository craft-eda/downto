-- Each call of a subprogram elaborates its declarations (LRM 14.6): a type whose
-- constraint is that of a parameter has the bounds of the call under way, also
-- after the function has called itself, and in an instance of a package.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: constant work.top(rtl).four = 4
-- CHECK-NEXT: constant work.top(rtl).one = 1
-- CHECK-NEXT: constant work.top(rtl).range_four = 4
-- CHECK-NEXT: constant work.top(rtl).range_one = 1
-- CHECK-NEXT: constant work.top(rtl).elements_three = 333
-- CHECK-NEXT: constant work.top(rtl).elements_two = 222
-- CHECK-NEXT: constant work.top(rtl).recursive = 123
-- CHECK-NEXT: constant work.top(rtl).packed_three = 23
-- CHECK-NEXT: constant work.top(rtl).packed_one = 21
-- CHECK-NOT: DT0
-- FILE: t.vhd
package gp is
  generic (n : natural);
  function sizes(x : bit_vector) return natural;
end package;
package body gp is
  function sizes(x : bit_vector) return natural is
    type list is array (1 to n) of x'subtype;
    variable v : list := (others => x);
  begin
    return 10 * v'length + v(1)'length;
  end function;
end package body;
entity top is
end entity;
architecture rtl of top is
  function g(x : bit_vector) return natural is
    type pair is array (1 to 2) of x'subtype;
    variable v : pair := (1 => x, 2 => x);
  begin
    return v(1)'length;
  end function;
  function by_range(x : bit_vector) return natural is
    type pair is array (1 to 2) of bit_vector(x'range);
    variable v : pair := (1 => x, 2 => x);
  begin
    return v(1)'length;
  end function;
  function elements(x : bit_vector) return natural is
    type item is record a : x'subtype; end record;
    type items is array (x'range) of item;
    type lists is array (1 to x'length) of items;
    variable v : lists := (others => (others => (a => x)));
  begin
    return 100 * v'length + 10 * v(1)'length + v(1)(x'left).a'length;
  end function;
  function nested(x : bit_vector) return natural is
    type pair is array (1 to 2) of x'subtype;
    variable v : pair;
    variable shorter : natural := 0;
  begin
    if x'length > 1 then
      shorter := nested(x(x'left to x'right - 1));
    end if;
    v := (others => x);
    return 10 * shorter + v(1)'length;
  end function;
  package two is new work.gp generic map (2);
  constant four : natural := g("0001");
  constant one : natural := g("1");
  constant range_four : natural := by_range("0001");
  constant range_one : natural := by_range("1");
  constant elements_three : natural := elements("001");
  constant elements_two : natural := elements("01");
  constant recursive : natural := nested("001");
  constant packed_three : natural := two.sizes("001");
  constant packed_one : natural := two.sizes("1");
begin
end architecture;
