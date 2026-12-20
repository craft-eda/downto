library ieee;
use ieee.std_logic_1164.all;

entity bus_probe is
  port (
    strobe : in  std_ulogic;
    data   : in  std_ulogic_vector(31 downto 0);
    last   : out std_ulogic_vector(31 downto 0)
  );
end entity bus_probe;

architecture behav of bus_probe is
  impure function capture return std_ulogic_vector is
  begin
    wait until strobe = '1';
    return data;
  end function;
begin
  watch : process is
  begin
    wait until strobe = '1';
    last <= capture;
    wait until strobe = '0';
  end process watch;
end architecture behav;
