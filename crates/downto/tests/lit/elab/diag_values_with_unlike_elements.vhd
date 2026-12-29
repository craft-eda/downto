-- A formal leaves the index ranges of its elements open, and the elements of
-- one value have different ones: in a part or the whole of the formal, at every
-- level, in length or in direction alone, and not in the first element. No range
-- is that of all of them, so none is given (LRM 5.3.2.2 e).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: generic g : ?
-- CHECK: generic h : ?
-- CHECK: generic d : ?
-- CHECK: generic g : ?
-- CHECK: port i : in ?
-- CHECK: port i : in ?
-- CHECK: port i : in ?
-- CHECK: port i : in ?
-- CHECK: port i : in ?
-- CHECK: port i : in ?
-- CHECK: port i : in ?
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives g(0 to 1)(0) the subtype bit_vector(0 to 1) and g(0 to 1)(1) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:part)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives h(0 to 2)(0).v the subtype bit_vector(0 to 1) and h(0 to 2)(2).v the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:records)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives d(1 to 2)(2)(0) the subtype bit_vector(0 to 1) and d(1 to 2)(2)(1) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:levels)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives g(0 to 1)(0) the subtype bit_vector(0 to 1) and g(0 to 1)(1) the subtype bit_vector(1 downto 0), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:direction)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0, 0) the subtype bit_vector(0 to 0) and i(1, 1) the subtype bit_vector(0 to 1), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:matrix)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0) the subtype bit_vector(0 to 1) and i(1) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:whole)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0) the subtype bit_vector(0 to 1) and i(2) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:named)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0 to 1)(0) the subtype bit_vector(0 to 1) and i(0 to 1)(1) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:ports)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0 to 1)(0) the subtype bit_vector(0 to 1) and i(0 to 1)(1) the subtype bit_vector(0 to 2), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:anonymous)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(1)(0) the subtype bit_vector(0 to 1) and i(1)(1) the subtype bit_vector(1 downto 0), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:nested)
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0472]: the actual gives i(0) the subtype words(0 to 1)(0 to 1) and i(1) the subtype words(0 to 0)(0 to 1), but the elements of an array have the same index ranges (LRM 5.3.2.2) (in instance :top:outer)
-- CHECK-NOT: error[
-- CHECK-NOT: warning[
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
  type pages is array (natural range <>) of words;
  type item is record k : bit; v : bit_vector; end record;
  type items is array (natural range <>) of item;
  type grid is array (natural range <>, natural range <>) of bit_vector;
  subtype down is bit_vector(1 downto 0);
end package;
use work.p.all;
entity gen is
  generic (g : words := (0 => "0"); h : items := (0 => ('0', "0")); d : pages := (0 => (0 => "0")));
end entity;
architecture rtl of gen is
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
entity deep is
  port (i : in pages);
end entity;
architecture rtl of deep is
begin
end architecture;
use work.p.all;
entity flat is
  port (i : in grid);
end entity;
architecture rtl of flat is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  constant c : words := ("01", "10", "111");
begin
  part : entity work.gen generic map (g(0 to 1) => ("01", "111"), g(2) => "01");
  records : entity work.gen generic map (h(0 to 2) => (('0', "01"), ('1', "11"), ('0', "001")));
  levels : entity work.gen generic map (d(0) => ("01", "10"), d(1 to 2) => (("00", "11"), ("01", "011")));
  direction : entity work.gen generic map (g(0 to 1) => ("01", down'("10")));
  matrix : entity work.flat port map (i => (("1", "0"), ("1", "11")));
  whole : entity work.prt port map (i => ("01", "111"));
  named : entity work.prt port map (i => c);
  ports : entity work.prt port map (i(0 to 1) => ("01", "111"), i(2) => "01");
  anonymous : entity work.prt port map (i(0 to 1) => inertial ("01", "111"));
  nested : entity work.deep port map (i => (("01", "10"), ("11", down'("00"))));
  outer : entity work.deep port map (i => (("01", "10"), (0 => "11")));
end architecture;
