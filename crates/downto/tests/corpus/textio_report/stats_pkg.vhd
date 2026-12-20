library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;

package stats_pkg is
  type count_array is array (natural range <>) of unsigned;

  function bin_bits(bins : positive) return natural;
  procedure write_counts(l : inout line; counts : in count_array);
  procedure write_hex(l : inout line; label_text : in string; value : in unsigned);
end package stats_pkg;

package body stats_pkg is
  function bin_bits(bins : positive) return natural is
  begin
    for b in 0 to 30 loop
      if 2 ** b >= bins then
        return b;
      end if;
    end loop;
    return 31;
  end function;

  procedure write_counts(l : inout line; counts : in count_array) is
  begin
    for i in counts'range loop
      write(l, string'(" ["));
      write(l, i, right, 2);
      write(l, string'("]="));
      write(l, to_integer(counts(i)));
    end loop;
  end procedure;

  procedure write_hex(l : inout line; label_text : in string; value : in unsigned) is
    constant digits : positive := (value'length + 3) / 4;
  begin
    write(l, label_text);
    write(l, string'("=0x"));
    hwrite(l, std_ulogic_vector(resize(value, 4 * digits)));
  end procedure;
end package body stats_pkg;
