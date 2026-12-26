-- Each package instance has callees of its own, with the types and values of
-- its generics, also for the functions its body alone declares (DS-3, DS-10,
-- LRM 4.9). A concatenation in the body is that of the array type of the
-- instance, which has more operations than the array of a generic type (LRM
-- 9.2.5). A call whose value elaboration knows is that value.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: line = work.bits.vec array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 4: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: line = work.top(rtl).numbers.vec array (type 0 range 1 downto 0) of type 4
-- CHECK-NEXT: type 6: work.top(rtl).numbers.vec array (type 0 range 4 downto 0) of type 4
-- CHECK-NEXT: type 7: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 8: work.top(rtl).numbers.vec array (type 0 range 1 downto 0) of type 4
-- CHECK-NEXT: type 9: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 10: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 11: work.bits.vec array (type 0 range 2 downto 0) of type 1
-- CHECK-NEXT: type 12: work.bits.vec array (type 0 range 0 to 3) of type 1
-- CHECK-NEXT: type 13: work.top(rtl).numbers.vec array (type 0 range 0 downto 0) of type 4
-- CHECK-NEXT: type 14: work.top(rtl).numbers.vec array (type 0 range 0 to 1) of type 4
-- CHECK-NEXT: port n : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 2, unresolved at
-- CHECK-NEXT: constant width of work.top(rtl).numbers : type 3 = 2 at
-- CHECK-NEXT: constant zero of work.top(rtl).numbers : type 4 = 0 at
-- CHECK-NEXT: constant last of work.top(rtl).numbers(body) : type 0 = 1 at
-- CHECK-NEXT: signal q : type 2, unresolved at
-- CHECK-NEXT: signal i : type 5, unresolved at
-- CHECK-NEXT: signal j : type 5, unresolved at
-- CHECK-NEXT: signal wide : type 6, unresolved at
-- CHECK-NEXT: process in block 0: assignment on b, n at
-- CHECK-NEXT: q <= subprogram 1(b, n) : type 2
-- CHECK-NEXT: process in block 0: assignment on j at
-- CHECK-NEXT: i <= subprogram 3(j, 1) : type 5
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: j <= (0, 0) (1 downto 0)
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: wide <= (0, 0, 0, 0, 0) (4 downto 0)
-- CHECK-NEXT: subprogram 0: function work.bits(body).first[work.word.vec return work.word.element] return type 1 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: return value x(3)
-- CHECK-NEXT: subprogram 1: function work.bits.rotate[work.word.vec, std.standard.integer return work.word.vec] return type 2 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: parameter by : constant in type 0 at
-- CHECK-NEXT: if (by = 0) : type 10
-- CHECK-NEXT: return value x
-- CHECK-NEXT: return value subprogram 1((x(2 downto 0) & subprogram 0(x)), (by - 1)) : type 2
-- CHECK-NEXT: subprogram 2: function work.top(rtl).numbers(body).first[work.word.vec return work.word.element] return type 4 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: return value x(1)
-- CHECK-NEXT: subprogram 3: function work.top(rtl).numbers.rotate[work.word.vec, std.standard.integer return work.word.vec] return type 5 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: parameter by : constant in type 0 at
-- CHECK-NEXT: if (by = 0) : type 10
-- CHECK-NEXT: return value x
-- CHECK-NEXT: return value subprogram 3((x(0 downto 0) & subprogram 2(x)), (by - 1)) : type 5
-- FILE: t.vhd
package word is
  generic (type element; width : positive; zero : element);
  type vec is array (natural range <>) of element;
  subtype line is vec(width - 1 downto 0);
  function clear(n : natural := width) return vec;
  function rotate(x : line; by : natural) return line;
end package;
package body word is
  constant last : natural := width - 1;
  function first(x : line) return element is
  begin
    return x(last);
  end function;
  function clear(n : natural := width) return vec is
    variable y : vec(n - 1 downto 0);
  begin
    y := (others => zero);
    return y;
  end function;
  function rotate(x : line; by : natural) return line is
  begin
    if by = 0 then
      return x;
    end if;
    return rotate(x(last - 1 downto 0) & first(x), by - 1);
  end function;
end package body;
package bits is new work.word generic map (element => bit, width => 4, zero => '0');
entity top is
  port (n : in natural; b : in work.bits.line);
end entity;
architecture rtl of top is
  package numbers is new work.word generic map (element => integer, width => 2, zero => 0);
  signal q : work.bits.line;
  signal i, j : numbers.line;
  signal wide : numbers.vec(4 downto 0);
begin
  q <= work.bits.rotate(b, n);
  i <= numbers.rotate(j, 1);
  j <= numbers.clear;
  wide <= numbers.clear(5);
end architecture;
