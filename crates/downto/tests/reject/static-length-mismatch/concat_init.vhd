library ieee;
use ieee.std_logic_1164.all;

entity preamble_gen is
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    sdo   : out std_ulogic
  );
end entity preamble_gen;

architecture rtl of preamble_gen is
  constant SYNC_WORD : std_ulogic_vector(11 downto 0) := "1010" & "1010" & "1011" & "01";
  signal shreg : std_ulogic_vector(11 downto 0) := (others => '0');
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      if start = '1' then
        shreg <= SYNC_WORD;
      else
        shreg <= shreg(10 downto 0) & '0';
      end if;
    end if;
  end process shift;
  sdo <= shreg(11);
end architecture rtl;
