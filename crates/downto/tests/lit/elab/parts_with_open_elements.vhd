-- The elements of an array have one index range. Where the declaration of the
-- formal leaves it open, a value gives it as an object does, at every level and
-- in records: literals, aggregates and constants beside signals (LRM 5.3.2.2 e 3).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT: constant c : words(0 to 1)(0 to 3) = ("0011" (0 to 3), "0101" (0 to 3)) (0 to 1)
-- CHECK-NEXT: signal s : bit_vector(0 to 3)
-- CHECK-NEXT: values: work.leaf(rtl)
-- CHECK-NEXT: generic g : words(0 to 2)(0 to 3) = ("0011" (0 to 3), "0101" (0 to 3), "1111" (0 to 3)) (0 to 2)
-- CHECK-NEXT: generic h : items(0 to 2) = ((k => '0', v => "001" (0 to 2)), (k => '1', v => "010" (0 to 2)), (k => '1', v => "111" (0 to 2))) (0 to 2)
-- CHECK-NEXT: generic m : grid(0 to 0, 0 to 1)(0 to 1) = ("10" (0 to 1), "01" (0 to 1)) (0 to 0) (0 to 1)
-- CHECK-NEXT: port i : in words(0 to 2)(0 to 3)
-- CHECK-NEXT: port j : in items(0 to 2)
-- CHECK-NEXT: constants: work.leaf(rtl)
-- CHECK-NEXT: generic g : words(0 to 2)(0 to 3) = ("1111" (0 to 3), "0011" (0 to 3), "0101" (0 to 3)) (0 to 2)
-- CHECK-NEXT: generic h : items(0 to 1) = ((k => '1', v => "00" (0 to 1)), (k => '1', v => "11" (0 to 1))) (0 to 1)
-- CHECK-NEXT: generic m : grid(0 to 0, 0 to 0) = ("1" (0 to 0)) (0 to 0) (0 to 0)
-- CHECK-NEXT: port i : in words(0 to 2)(0 to 3)
-- CHECK-NEXT: port j : in items(0 to 1)
-- CHECK-NOT: error[
-- CHECK-NOT: warning[
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  type item is record k : bit; v : bit_vector; end record;
  type items is array (natural range <>) of item;
  type grid is array (natural range <>, natural range <>) of bit_vector;
end package;
use work.p.all;
entity leaf is
  generic (g : words; h : items; m : grid);
  port (i : in words; j : in items);
end entity;
architecture rtl of leaf is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  constant c : words(0 to 1)(0 to 3) := ("0011", "0101");
  signal s : bit_vector(0 to 3);
begin
  values : entity work.leaf
    generic map (
      g(0 to 1) => ("0011", "0101"), g(2) => "1111",
      h(0 to 1) => (('0', "001"), ('1', "010")), h(2) => ('1', "111"), 
      m(0, 0) => "10", m(0, 1) => "01")
    port map (
      i(0 to 1) => ("0011", "0101"), i(2) => s,
      j(0) => ('0', "11"), j(1 to 2) => (('0', "00"), ('1', "01")));
  constants : entity work.leaf
    generic map (
      g(0) => "1111", g(1 to 2) => c,
      h(0).k => '1', h(0).v => "00", h(1) => ('1', "11"),
      m => (0 => (0 => "1")))
    port map (
      i(0) => s, i(1 to 2) => c,
      j(0).k => '1', j(0).v => s(0 to 2), j(1) => ('0', "000"));
end architecture;
