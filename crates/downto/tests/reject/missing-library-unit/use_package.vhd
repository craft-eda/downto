library ieee;
use ieee.std_logic_1164.all;
use work.crc_tables.all;

entity crc8_check is
  generic (POLY : std_ulogic_vector(7 downto 0) := x"07");
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    valid : in  std_ulogic;
    data  : in  std_ulogic_vector(7 downto 0);
    crc   : out std_ulogic_vector(7 downto 0)
  );
end entity crc8_check;

architecture rtl of crc8_check is
  signal state : std_ulogic_vector(7 downto 0) := (others => '0');
begin
  process (clk) is
    variable c : std_ulogic_vector(7 downto 0);
  begin
    if rising_edge(clk) then
      c := (others => '0') when start = '1' else state;
      if valid = '1' then
        c := c xor data;
        for i in 0 to 7 loop
          c := (c(6 downto 0) & '0') xor (POLY and (7 downto 0 => c(7)));
        end loop;
      end if;
      state <= c;
    end if;
  end process;
  crc <= state;
end architecture rtl;
