-- With a conversion in both parts of an association, that of the actual part
-- gives the type of the part of the port that the formal part names, and that of
-- the formal part the type of the actual (LRM 6.5.7.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0302]: expression of type bit_vector where type bit is required
-- FILE: t.vhd
package p is
  function to_bit (i : integer) return bit;
  function to_int (b : bit) return integer;
end package;
package body p is
  function to_bit (i : integer) return bit is begin return '0'; end function;
  function to_int (b : bit) return integer is begin return 0; end function;
end package body;
entity leaf is
  port (x : inout bit_vector(1 downto 0); y : inout bit);
end entity;
architecture rtl of leaf is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal i, j : integer;
  signal v : bit_vector(1 downto 0);
  function same (v : bit_vector) return bit_vector is begin return v; end function;
begin
  legal : entity work.leaf
    port map (to_int(x(0)) => to_bit(i), x(1) => v(0), to_int(y) => to_bit(j));
  whole : entity work.leaf
    port map (to_int(x(0)) => same(v), x(1) => v(0), y => v(1));
end architecture;
