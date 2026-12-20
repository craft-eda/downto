library ieee;
use ieee.std_logic_1164.all;

entity i2c_pads is
  port (
    scl_oe, sda_oe : in    std_ulogic;
    scl, sda       : inout std_logic;
    bus_idle       : out   boolean
  );
end entity i2c_pads;

architecture rtl of i2c_pads is
  constant PULLED_UP : std_logic_vector(1 downto 0) := "hH";
  signal lines       : std_logic_vector(1 downto 0);
begin
  scl <= '0' when scl_oe = '1' else 'Z';
  sda <= '0' when sda_oe = '1' else 'Z';
  scl <= 'H';
  sda <= 'H';

  lines    <= scl & sda;
  bus_idle <= lines = PULLED_UP;
end architecture rtl;

-- The external pull-ups are modelled as weak drivers so the resolved
-- value of an idle line is 'H'.
