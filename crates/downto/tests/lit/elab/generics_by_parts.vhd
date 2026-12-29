-- A generic associated by its parts has the value they make together, each
-- converted to the subtype of its part (LRM 6.5.7.1, 14.3.3.2), and the index
-- ranges the generic leaves open are those of the parts (5.3.2.2 e). Generics and
-- ports after it use the value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: generic g : integer = 4
-- CHECK: i: work.leaf(rtl)
-- CHECK-NEXT: generic v : bit_vector(7 downto 0) = "10100001" (7 downto 0)
-- CHECK-NEXT: generic r : recs(1 downto 0) = ((a => 5, s => "ab" (1 to 2)), (a => 4, s => "xy" (1 to 2))) (1 downto 0)
-- CHECK-NEXT: generic m : matrix = (1, 2, 3, 4) (0 to 1) (0 to 1)
-- CHECK-NEXT: generic s : string(1 to 4) = "abcd" (1 to 4)
-- CHECK-NEXT: generic w : words(0 to 1)(0 to 3) = ("0111" (0 to 3), "0110" (0 to 3)) (0 to 1)
-- CHECK-NEXT: generic n : natural = 9
-- CHECK-NEXT: port d : in bit_vector(9 downto 0)
-- CHECK-NEXT: constant k : integer = 11
-- CHECK-NEXT: j: work.leaf(rtl)
-- CHECK-NEXT: generic v : bit_vector(7 downto 0) = "00000000" (7 downto 0)
-- CHECK-NEXT: generic r : recs(1 downto 0) = ((a => 1, s => "aa" (1 to 2)), (a => 2, s => "bb" (1 to 2))) (1 downto 0)
-- CHECK-NEXT: generic m : matrix(0 to 1, 0 to 1) = (1, 2, 3, 4) (0 to 1) (0 to 1)
-- CHECK-NEXT: generic s : string(5 to 9) = "abcde" (5 to 9)
-- CHECK-NEXT: generic w : words(3 to 4)(1 to 2) = ("01" (1 to 2), "10" (1 to 2)) (3 to 4)
-- CHECK-NEXT: generic n : natural = 6
-- CHECK-NEXT: port d : in bit_vector(6 downto 0)
-- CHECK-NEXT: constant k : integer = 11
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type rec is record a : integer; s : string(1 to 2); end record;
  type recs is array (natural range <>) of rec;
  type matrix is array (0 to 1, 0 to 1) of integer;
  type words is array (natural range <>) of bit_vector;
end package;
use work.p.all;
entity leaf is
  generic (
    v : bit_vector(7 downto 0);
    r : recs(1 downto 0);
    m : matrix;
    s : string;
    w : words;
    n : natural := s'length + r(1).a);
  port (d : in bit_vector(n downto 0));
end entity;
architecture rtl of leaf is
  constant k : integer := m(1, 0) + v'length;
begin
end architecture;
entity top is
  generic (g : integer := 4);
end entity;
architecture rtl of top is
  signal d : bit_vector(9 downto 0);
begin
  i : entity work.leaf
    generic map (
      v(7 downto 4) => x"a", v(0) => '1', v(3 downto 1) => (others => '0'),
      r(0).a => g, r(0).s => "xy", r(1) => (5, "ab"),
      m(1, 0) => 3, m(0, 0) => 1, m(0, 1) => 2, m(1, 1) => g,
      s(2 to 4) => "bcd", s(1) => 'a',
      w(1)(2 to 3) => "10", w(0) => "0111", w(1)(0 to 1) => "01")
    port map (d => d);
  j : entity work.leaf
    generic map (
      v => x"00", r => ((1, "aa"), (2, "bb")), m => ((1, 2), (3, 4)),
      s(5) => 'a', s(6 to 9) => "bcde",
      w(4)(1 to 2) => "10", w(3)(1) => '0', w(3)(2) => '1')
    port map (d => d(6 downto 0));
end architecture;
