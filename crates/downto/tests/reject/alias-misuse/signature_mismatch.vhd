package crc_util is
  function crc8_step(crc : bit_vector(7 downto 0); data : bit) return bit_vector;
end package crc_util;

package body crc_util is
  function crc8_step(crc : bit_vector(7 downto 0); data : bit) return bit_vector is
    variable fb : bit;
    variable r  : bit_vector(7 downto 0);
  begin
    fb := crc(7) xor data;
    r := crc(6 downto 0) & '0';
    if fb = '1' then
      r := r xor x"07";
    end if;
    return r;
  end function;
end package body crc_util;

use work.crc_util.all;

entity crc8_serial is
  port (clk, din : in bit; crc : out bit_vector(7 downto 0));
end entity crc8_serial;

architecture rtl of crc8_serial is
  alias step is crc8_step [bit_vector, bit return natural];
  signal state : bit_vector(7 downto 0) := (others => '0');
begin
  shift : process (clk) is
  begin
    if clk'event and clk = '1' then
      state <= step(state, din);
    end if;
  end process shift;
  crc <= state;
end architecture rtl;
