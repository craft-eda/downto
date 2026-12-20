package sensor_cfg is
  type calib_t is record
    gain   : integer range -128 to 127;
    offset : integer range -1024 to 1023;
  end record;
  constant MAX_OFFSET : integer := calib_t'high;
end package sensor_cfg;

library ieee;
use ieee.std_logic_1164.all;
use work.sensor_cfg.all;

entity sensor_trim is
  port (
    raw     : in  integer range -2048 to 2047;
    calib   : in  calib_t;
    trimmed : out integer
  );
end entity sensor_trim;

architecture rtl of sensor_trim is
begin
  trimmed <= raw * calib.gain / 64 + calib.offset;
  assert calib.offset <= MAX_OFFSET severity error;
end architecture rtl;
