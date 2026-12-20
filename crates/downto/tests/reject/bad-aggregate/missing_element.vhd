library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package timer_cfg is
  type timer_t is record
    period  : unsigned(15 downto 0);
    compare : unsigned(15 downto 0);
    enable  : std_ulogic;
  end record;
  type timer_array is array (natural range <>) of timer_t;

  constant DEFAULT_TIMER : timer_t := (period => x"03E8", compare => x"01F4");
end package timer_cfg;

library ieee;
use ieee.std_logic_1164.all;
use work.timer_cfg.all;

entity timers is
  generic (COUNT : positive := 4);
  port (clk : in std_ulogic; cfg_out : out timer_array(0 to COUNT - 1));
end entity timers;

architecture rtl of timers is
begin
  cfg_out <= (others => DEFAULT_TIMER);
end architecture rtl;
