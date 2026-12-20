package modes is
  type mode_t is (OFF, LOW, HIGH);
  type level_t is (OFF_LEVEL, LOW_LEVEL, HIGH_LEVEL);
end package modes;

library ieee;
use ieee.std_logic_1164.all;
use work.modes.all;

entity fan_ctrl is
  port (clk : in std_ulogic; mode : in mode_t; level : out level_t);
end entity fan_ctrl;

architecture rtl of fan_ctrl is
begin
  map_mode : process (clk) is
  begin
    if rising_edge(clk) then
      level <= level_t(mode);
    end if;
  end process map_mode;
end architecture rtl;

-- The level type drives the PWM table; the mode comes from the host
-- register map. Both enumerate the same three settings in order.
