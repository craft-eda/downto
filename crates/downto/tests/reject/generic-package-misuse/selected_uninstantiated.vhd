package crc_gpkg is
  generic (POLY : bit_vector(7 downto 0));
  function next_crc(crc : bit_vector(7 downto 0); data : bit) return bit_vector;
end package crc_gpkg;

package body crc_gpkg is
  function next_crc(crc : bit_vector(7 downto 0); data : bit) return bit_vector is
    variable r : bit_vector(7 downto 0) := crc(6 downto 0) & '0';
  begin
    if (crc(7) xor data) = '1' then
      r := r xor POLY;
    end if;
    return r;
  end function;
end package body crc_gpkg;

package crc8_atm is new work.crc_gpkg generic map (POLY => x"07");

entity hec_check is
  port (clk, din : in bit; hec : out bit_vector(7 downto 0));
end entity hec_check;

architecture rtl of hec_check is
  signal crc : bit_vector(7 downto 0) := (others => '0');
begin
  step : process (clk) is
  begin
    if clk'event and clk = '1' then
      crc <= work.crc_gpkg.next_crc(crc, din);
    end if;
  end process step;
  hec <= crc;
end architecture rtl;
