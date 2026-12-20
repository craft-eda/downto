package adc_limits is
  subtype code_t is integer range 0.0 to 4095.0;
  constant MID_SCALE : integer := 2048;
  function clamp(v : integer) return integer;
end package adc_limits;

package body adc_limits is
  function clamp(v : integer) return integer is
  begin
    if v < 0 then
      return 0;
    elsif v > 4095 then
      return 4095;
    end if;
    return v;
  end function;
end package body adc_limits;

use work.adc_limits.all;

entity adc_clamp is
  port (raw : in integer range 0 to 4095; code : out integer);
end entity adc_clamp;

architecture rtl of adc_clamp is
begin
  code <= clamp(raw - MID_SCALE) + MID_SCALE;
end architecture rtl;
