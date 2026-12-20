package util_pkg is
  constant WORD_BITS : positive := 16;
  function clog2(n : positive) return natural;
end package util_pkg;

package body util_pkg is
  function clog2(n : positive) return natural is
    variable r : natural := 0;
  begin
    while 2 ** r < n loop
      r := r + 1;
    end loop;
    return r;
  end function;
end package body util_pkg;

package sizing_pkg is
  generic (DEPTH : positive);
  constant ADDR_BITS : natural := DEPTH;
end package sizing_pkg;

package fifo64_util is new work.util_pkg generic map (DEPTH => 64);

use work.fifo64_util.all;

entity fifo64_ptr is
  port (wr_ptr : in natural; slot : out natural);
end entity fifo64_ptr;

architecture rtl of fifo64_ptr is
begin
  slot <= wr_ptr mod 2 ** ADDR_BITS;
end architecture rtl;
