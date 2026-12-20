library ieee;
use ieee.std_logic_1164.all;

package i2c_cfg is
  type bus_cfg is record
    prescale  : natural range 0 to 255;
    fast_mode : boolean;
    retries   : natural range 0 to 7;
  end record;
  constant BOARD_I2C : bus_cfg := (
    prescale  => 300,
    fast_mode => false,
    retries   => 3
  );
end package i2c_cfg;

library ieee;
use ieee.std_logic_1164.all;
use work.i2c_cfg.all;

entity i2c_clkgen is
  port (
    clk : in  std_ulogic;
    scl : out std_ulogic
  );
end entity i2c_clkgen;

architecture rtl of i2c_clkgen is
  signal count : natural range 0 to 255 := 0;
  signal level : std_ulogic := '1';
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if count = BOARD_I2C.prescale then
        count <= 0;
        level <= not level;
      else
        count <= count + 1;
      end if;
    end if;
  end process step;
  scl <= level;
end architecture rtl;
