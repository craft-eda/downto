package traffic is
  type phase_t is (NORTH_SOUTH, EAST_WEST, PEDESTRIAN);
  type durations_t is array (0 to 2) of positive;
  constant DURATIONS : durations_t := (30, 25, 10);
end package traffic;

library ieee;
use ieee.std_logic_1164.all;
use work.traffic.all;

entity phase_timer is
  port (clk : in std_ulogic; phase : in phase_t; expired : out std_ulogic);
end entity phase_timer;

architecture rtl of phase_timer is
  signal elapsed : natural := 0;
begin
  count : process (clk) is
  begin
    if rising_edge(clk) then
      if elapsed >= DURATIONS(phase) then
        elapsed <= 0;
        expired <= '1';
      else
        elapsed <= elapsed + 1;
        expired <= '0';
      end if;
    end if;
  end process count;
end architecture rtl;
