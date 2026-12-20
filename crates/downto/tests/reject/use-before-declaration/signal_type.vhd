library ieee;
use ieee.std_logic_1164.all;

entity spi_slave_fsm is
  port (
    sclk  : in  std_ulogic;
    cs_n  : in  std_ulogic;
    mosi  : in  std_ulogic;
    byte  : out std_ulogic_vector(7 downto 0);
    ready : out std_ulogic
  );
end entity spi_slave_fsm;

architecture rtl of spi_slave_fsm is
  signal phase : phase_t := SHIFTING;
  type phase_t is (SHIFTING, COMPLETE);
  signal shreg : std_ulogic_vector(7 downto 0) := (others => '0');
  signal count : natural range 0 to 7 := 0;
begin
  process (sclk, cs_n) is
  begin
    if cs_n = '1' then
      count <= 0;
      phase <= SHIFTING;
    elsif rising_edge(sclk) then
      shreg <= shreg(6 downto 0) & mosi;
      if count = 7 then
        phase <= COMPLETE;
      end if;
      count <= (count + 1) mod 8;
    end if;
  end process;
  byte  <= shreg;
  ready <= '1' when phase = COMPLETE else '0';
end architecture rtl;
