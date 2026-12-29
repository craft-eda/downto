-- The associations of a port by its elements, slices and record elements, in
-- any order, give each scalar subelement once (LRM 6.5.7.1). An index range that
-- the port leaves open goes from the lowest to the highest index given, in the
-- direction of the index subtype, or is that of the actual of the element
-- (5.3.2.2 e 2, e 3). A slice of a slice is one of the port (8.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: i: work.leaf(rtl)
-- CHECK-NEXT: port d : in bit_vector(3 downto 0)
-- CHECK-NEXT: port u : in bit_vector(1 to 4)
-- CHECK-NEXT: port r : in recs(0 to 1)
-- CHECK-NEXT: port m : in matrix
-- CHECK-NEXT: port c : in by_colour
-- CHECK-NEXT: port o : in bit_vector(5 to 7)
-- CHECK-NEXT: port f : in falling(6 downto 4)
-- CHECK-NEXT: port w : in words(2 to 3)(1 downto 0)
-- CHECK-NEXT: port x : in words(0 to 1)(0 to 3)
-- CHECK-NEXT: port om : in open_matrix(4 to 5, red to green)
-- CHECK-NEXT: port n : in bit_vector(1 to 0)
-- CHECK-NEXT: signal s : bit_vector(5 to 7)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type rec is record a : bit; v : bit_vector(3 downto 0); end record;
  type recs is array (natural range <>) of rec;
  type matrix is array (0 to 1, 2 downto 1) of bit;
  type words is array (natural range <>) of bit_vector;
  type colour is (red, green, blue);
  type by_colour is array (colour) of bit;
  type open_matrix is array (natural range <>, colour range <>) of bit;
  subtype down is integer range 15 downto 0;
  type falling is array (down range <>) of bit;
end package;
use work.p.all;
entity leaf is
  port (
    d : in bit_vector(3 downto 0);
    u : in bit_vector(1 to 4);
    r : in recs(0 to 1);
    m : in matrix;
    c : in by_colour;
    o : in bit_vector;
    f : in falling;
    w : in words;
    x : in words(0 to 1);
    om : in open_matrix;
    n : in bit_vector(1 to 0) := (others => '0'));
end entity;
architecture rtl of leaf is
  signal s : bit_vector(o'range);
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal a, b : bit;
  signal v2 : bit_vector(1 downto 0);
  signal v4 : bit_vector(0 to 3);
  signal e : rec;
begin
  i : entity work.leaf
    port map (
      d(0) => a, d(3) => b, d(2 downto 1) => v2,
      u(1 to 4)(2 to 4)(2) => a, u(1) => b, u(3 to 4)(3 to 4) => v2,
      r(1).v(3 downto 1) => "101", r(1).v(0) => a, r(1).a => b, r(0) => e,
      m(0, 2) => a, m(1, 1) => b, m(1, 2) => a, m(0, 1) => b,
      c(green to blue) => "10", c(red) => a,
      o(7) => a, o(5 to 6) => v2,
      f(4) => a, f(6 downto 5) => "10",
      w(2) => v2, w(3) => v2,
      x(0) => v4, x(1)(0) => a, x(1)(1 to 3) => "101",
      om(4, red) => a, om(4, green) => b, om(5, red) => a, om(5, green) => b,
      n(1 to 0) => "");
end architecture;
