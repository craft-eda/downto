-- Bit statistics of a word: population count, parity, and the numbers of
-- leading and trailing zeros, registered.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package bit_stats_pkg is
  function count_width (width : positive) return positive;
  function popcount (v : std_ulogic_vector) return natural;
  function leading_zeros (v : std_ulogic_vector) return natural;
  function trailing_zeros (v : std_ulogic_vector) return natural;
end package bit_stats_pkg;

package body bit_stats_pkg is
  function count_width (width : positive) return positive is
  begin
    return integer(ceil(log2(real(width + 1))));
  end function count_width;

  function popcount (v : std_ulogic_vector) return natural is
    variable n : natural := 0;
  begin
    for i in v'range loop
      if v(i) = '1' then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function popcount;

  function leading_zeros (v : std_ulogic_vector) return natural is
    alias norm : std_ulogic_vector(v'length - 1 downto 0) is v;
  begin
    for i in norm'range loop
      if norm(i) = '1' then
        return norm'high - i;
      end if;
    end loop;
    return v'length;
  end function leading_zeros;

  function trailing_zeros (v : std_ulogic_vector) return natural is
    alias norm : std_ulogic_vector(v'length - 1 downto 0) is v;
  begin
    for i in norm'reverse_range loop
      if norm(i) = '1' then
        return i;
      end if;
    end loop;
    return v'length;
  end function trailing_zeros;
end package body bit_stats_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.bit_stats_pkg.all;

entity bit_stats is
  generic (WIDTH : positive := 16);
  port (
    clk    : in  std_ulogic;
    word   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    ones   : out unsigned(count_width(WIDTH) - 1 downto 0);
    parity : out std_ulogic;
    lzc    : out unsigned(count_width(WIDTH) - 1 downto 0);
    tzc    : out unsigned(count_width(WIDTH) - 1 downto 0)
  );
end entity bit_stats;

architecture rtl of bit_stats is
  constant CW : positive := count_width(WIDTH);
begin
  regs : process (clk) is
  begin
    if rising_edge(clk) then
      ones   <= to_unsigned(popcount(word), CW);
      parity <= xor word;
      lzc    <= to_unsigned(leading_zeros(word), CW);
      tzc    <= to_unsigned(trailing_zeros(word), CW);
    end if;
  end process regs;
end architecture rtl;
