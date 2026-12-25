-- The generics and ports of a component that a package instance declares have
-- the types that instance gives them, beside the generic types of the
-- component itself (DS-3, DS-6, LRM 4.9, 6.8).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: real = std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 4: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 4 range 3 downto 0) of type 2
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 4 range 1 downto 0) of type 2
-- CHECK-NEXT: constant width of work.top(rtl).local : type 0 = 2 at
-- CHECK-NEXT: signal i : type 1, unresolved at
-- CHECK-NEXT: signal b : type 2, unresolved at
-- CHECK-NEXT: signal r : type 3, unresolved at
-- CHECK-NEXT: signal q4 : type 5, unresolved at
-- CHECK-NEXT: signal q2 : type 6, unresolved at
-- CHECK-NEXT: instance u in block 0: black box work.cells4.cell at
-- CHECK-NEXT: generic own_t : type is type 3
-- CHECK-NEXT: generic n : type 0 = 4
-- CHECK-NEXT: generic seed : type 1 = 7
-- CHECK-NEXT: port d : in type 1
-- CHECK-NEXT: port o : in type 3
-- CHECK-NEXT: port q : out type 5
-- CHECK-NEXT: port 0 => i
-- CHECK-NEXT: port 1 => r
-- CHECK-NEXT: port 2 => q4
-- CHECK-NEXT: instance v in block 0: black box work.top(rtl).local.cell at
-- CHECK-NEXT: generic own_t : type is type 3
-- CHECK-NEXT: generic n : type 0 = 2
-- CHECK-NEXT: generic seed : type 2 = '1'
-- CHECK-NEXT: port d : in type 2
-- CHECK-NEXT: port o : in type 3
-- CHECK-NEXT: port q : out type 6
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => r
-- CHECK-NEXT: port 2 => q2
-- FILE: t.vhd
package cells is
  generic (
    width : positive;
    type item_t);
  component cell is
    generic (
      type own_t;
      n    : positive := width;
      seed : item_t);
    port (
      d : in item_t;
      o : in own_t;
      q : out bit_vector(n - 1 downto 0));
  end component;
  alias again is cell;
end package;
package cells4 is new work.cells generic map (width => 4, item_t => integer);
entity top is
end entity;
architecture rtl of top is
  package local is new work.cells generic map (width => 2, item_t => bit);
  signal i : integer;
  signal b : bit;
  signal r : real;
  signal q4 : bit_vector(3 downto 0);
  signal q2 : bit_vector(1 downto 0);
begin
  u : component work.cells4.again
    generic map (own_t => real, seed => 7)
    port map (d => i, o => r, q => q4);
  v : component local.cell
    generic map (own_t => real, seed => '1')
    port map (d => b, o => r, q => q2);
end architecture;
