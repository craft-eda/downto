-- A black box has generics of every class: a type, subprograms with an actual
-- and with the default `<>`, a package and a constant of the generic type
-- (DS-3, DS-6, LRM 6.5.3 to 6.5.6.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 2 downto 0) of type 1
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK-NEXT: instance u in block 0: black box work.top(rtl).store at
-- CHECK-NEXT: generic item_t : type is type 2
-- CHECK-NEXT: generic weight : subprogram is work.top(rtl).length[std.standard.bit_vector return std.standard.integer]
-- CHECK-NEXT: generic "=" : subprogram is predefined binary Eq of std.standard.bit_vector
-- CHECK-NEXT: generic c : package is work.count3
-- CHECK-NEXT: generic reset : type 2 = "010" (2 downto 0)
-- CHECK-NEXT: port d : in type 2
-- CHECK-NEXT: port 0 => s
-- FILE: t.vhd
package counter is
  generic (
    start : integer);
end package;
package count3 is new work.counter generic map (start => 3);
entity top is
end entity;
architecture rtl of top is
  component store is
    generic (
      type item_t;
      function weight (x : item_t) return natural;
      function "=" (l, r : item_t) return boolean is <>;
      package c is new work.counter generic map (<>);
      reset : item_t);
    port (
      d : in item_t);
  end component;
  function length (x : bit_vector) return natural is
  begin
    return x'length;
  end function;
  signal s : bit_vector(2 downto 0);
begin
  u : store
    generic map (
      item_t => bit_vector(2 downto 0),
      weight => length,
      c      => work.count3,
      reset  => "010")
    port map (d => s);
end architecture;
