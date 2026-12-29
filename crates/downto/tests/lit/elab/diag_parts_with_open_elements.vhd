-- Parts of a formal whose elements have open index ranges, with values that
-- give them others: another length, or the same one with other index values
-- (LRM 5.3.2.2 e).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: generic g : ?
-- CHECK: generic g : ?
-- CHECK: generic h : ?
-- CHECK: port i : in ?
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actuals give g(0 to 1) the subtype bit_vector(0 to 3) and g(2 to 3) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:lengths)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actuals give g(0 to 1) the subtype bit_vector(3 downto 0) and g(2) the subtype bit_vector(0 to 3), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:ranges)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actuals give h(0).v the subtype bit_vector(0 to 2) and h(1 to 2).v the subtype bit_vector(0 to 1), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:records)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actuals give i(0 to 1) the subtype bit_vector(0 to 2) and i(2) the subtype bit_vector(0 to 3), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:signals)
-- CHECK-NOT: error[
-- CHECK-NOT: warning[
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  type item is record k : bit; v : bit_vector; end record;
  type items is array (natural range <>) of item;
end package;
use work.p.all;
entity gen is
  generic (g : words);
end entity;
architecture rtl of gen is
begin
end architecture;
use work.p.all;
entity rec is
  generic (h : items);
end entity;
architecture rtl of rec is
begin
end architecture;
use work.p.all;
entity prt is
  port (i : in words);
end entity;
architecture rtl of prt is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  constant c : words(0 to 1)(3 downto 0) := ("0011", "0101");
  signal s : bit_vector(0 to 3);
begin
  lengths : entity work.gen generic map (g(0 to 1) => ("0011", "0101"), g(2 to 3) => ("111", "000"));
  ranges : entity work.gen generic map (g(0 to 1) => c, g(2) => "1111");
  records : entity work.rec generic map (h(0) => ('0', "001"), h(1 to 2) => (('1', "01"), ('0', "10")));
  signals : entity work.prt port map (i(0 to 1) => ("011", "101"), i(2) => s);
end architecture;
