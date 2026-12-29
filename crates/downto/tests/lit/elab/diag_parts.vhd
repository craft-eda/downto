-- Each scalar subelement of a formal that is associated by its parts has exactly
-- one association (LRM 6.5.7.1). One left out, one associated twice, also by an
-- element and a slice around it, an index or slice outside the formal or a slice
-- of the other direction (8.4, 8.5), and elements given other index ranges
-- (5.3.2.2 e) are reported at the association, once for each formal.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: d(1) is not associated: each element of port d, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_one)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: d(2 downto 1) are not associated: each element of port d, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_some)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: r(1).v is not associated: each element of port r, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_member)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: r(1).v(0) is not associated: each element of port r, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_in_member)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: m(1, 0) is not associated: each element of port m, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_matrix)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: o(4) is not associated: each element of port o, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_open)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: c(green) is not associated: each element of generic c, which is associated individually, needs an actual (LRM 6.5.7.1) (in instance :top:missing_generic)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: d(1) is associated more than once: each element of port d needs exactly one actual (LRM 6.5.7.1) (in instance :top:twice_element)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: d(1) is associated more than once: each element of port d needs exactly one actual (LRM 6.5.7.1) (in instance :top:twice_slices)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: d(2) is associated more than once: each element of port d needs exactly one actual (LRM 6.5.7.1) (in instance :top:twice_in_slice)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: r(0) is associated more than once: each element of port r needs exactly one actual (LRM 6.5.7.1) (in instance :top:twice_whole_member)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: m(0, 0) is associated more than once: each element of port m needs exactly one actual (LRM 6.5.7.1) (in instance :top:twice_matrix)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: g(1) is associated more than once: each element of generic g needs exactly one actual (LRM 6.5.7.1) (in instance :top:twice_generic)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0406]: index 4 is outside the index range 3 downto 0 (in instance :top:outside)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0406]: slice 4 downto 3 is outside the index range 3 downto 0 (in instance :top:outside_slice)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0406]: index 1 is outside the index range 3 downto 2 (in instance :top:outside_nested)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0406]: slice 0 to 3 is ascending, but its prefix has the index range 3 downto 0 (in instance :top:direction)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0406]: slice 3 downto 2 is descending, but its prefix has the index range 2 to 3 (in instance :top:direction_open)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: index 0 of generic s is outside the index subtype positive (LRM 5.3.2.2, 8.4) (in instance :top:below_index_subtype)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0472]: the actuals give w(0) the subtype bit_vector(1 downto 0) and w(1) the subtype bit_vector(1 to 3), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:ranges)
-- FILE: t.vhd
package p is
  type rec is record a : bit; v : bit_vector(1 downto 0); end record;
  type recs is array (natural range <>) of rec;
  type matrix is array (0 to 1, 0 to 1) of bit;
  type words is array (natural range <>) of bit_vector;
  type colour is (red, green, blue);
  type by_colour is array (colour) of bit;
end package;
use work.p.all;
entity leaf is
  generic (g : bit_vector(3 downto 0) := x"0"; c : by_colour := "000"; s : string := "");
  port (
    d : in bit_vector(3 downto 0) := x"0";
    r : in recs(0 to 1) := (others => ('0', "00"));
    m : in matrix := ("00", "00");
    o : in bit_vector := "0";
    w : in words := (0 => "0"));
end entity;
architecture rtl of leaf is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal a : bit;
  signal v2 : bit_vector(1 downto 0);
  signal v3 : bit_vector(1 to 3);
begin
  missing_one : entity work.leaf port map (d(0) => a, d(3 downto 2) => v2);
  missing_some : entity work.leaf port map (d(3) => a, d(0) => a);
  missing_member : entity work.leaf port map (r(0).a => a, r(0).v => v2, r(1).a => a);
  missing_in_member : entity work.leaf
    port map (r(0) => (a, v2), r(1).a => a, r(1).v(1) => a);
  missing_matrix : entity work.leaf port map (m(0, 0) => a, m(0, 1) => a, m(1, 1) => a);
  missing_open : entity work.leaf port map (o(3) => a, o(5) => a);
  missing_generic : entity work.leaf generic map (c(red) => '1', c(blue) => '1');
  twice_element : entity work.leaf
    port map (d(1) => a, d(1) => a, d(0) => a, d(3 downto 2) => v2);
  twice_slices : entity work.leaf port map (d(3 downto 1) => v3, d(1 downto 0) => v2);
  twice_in_slice : entity work.leaf port map (d(3 downto 0) => x"0", d(2) => a);
  twice_whole_member : entity work.leaf port map (r(0) => (a, v2), r(0).a => a, r(1) => (a, v2));
  twice_matrix : entity work.leaf
    port map (m(0, 0) => a, m(0, 1) => a, m(0, 0) => a, m(1, 0) => a, m(1, 1) => a);
  twice_generic : entity work.leaf generic map (g(3 downto 1) => "000", g(1 downto 0) => "00");
  outside : entity work.leaf port map (d(4) => a, d(3 downto 0) => x"0");
  outside_slice : entity work.leaf port map (d(4 downto 3) => v2, d(2 downto 0) => v3);
  outside_nested : entity work.leaf port map (d(3 downto 2)(1) => a, d(3 downto 0) => x"0");
  direction : entity work.leaf port map (d(0 to 3) => x"0");
  direction_open : entity work.leaf port map (o(3 downto 2) => v2);
  below_index_subtype : entity work.leaf generic map (s(0) => 'a', s(1) => 'b');
  ranges : entity work.leaf port map (w(0) => v2, w(1) => v3);
  legal : entity work.leaf port map (d(1) => a, d(0) => a, d(3 downto 2) => v2);
end architecture;
