library ieee;
use ieee.std_logic_1164.all;

entity bus_monitor is
  port (
    valid : in std_ulogic;
    data  : in std_ulogic_vector(15 downto 0)
  );
end entity bus_monitor;

architecture behav of bus_monitor is
begin
  watch : process is
    variable beats   : natural := 0;
    variable last    : std_ulogic_vector(15 downto 0) := (others => '0');
  begin
    wait on beats;
    if valid = '1' then
      beats := beats + 1;
      assert data /= last
        report "repeated beat " & integer'image(beats)
        severity warning;
      last := data;
    end if;
  end process watch;
end architecture behav;
