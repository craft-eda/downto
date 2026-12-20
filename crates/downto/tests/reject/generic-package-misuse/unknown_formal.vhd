package scaler_gpkg is
  generic (
    NUMERATOR   : positive;
    DENOMINATOR : positive
  );
  function scale(x : integer) return integer;
end package scaler_gpkg;

package body scaler_gpkg is
  function scale(x : integer) return integer is
  begin
    return x * NUMERATOR / DENOMINATOR;
  end function;
end package body scaler_gpkg;

package to_millivolts is new work.scaler_gpkg generic map (NUMERATOR => 3300, DIVISOR => 4096);

use work.to_millivolts.all;

entity adc_scale is
  port (raw : in natural range 0 to 4095; mv : out integer);
end entity adc_scale;

architecture rtl of adc_scale is
begin
  mv <= scale(raw);
end architecture rtl;
