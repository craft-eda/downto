package filter_params is
  subtype coefficient is real range -1.0 to 1.0;
  type coef_array is array (natural range <>) of coefficient;
  constant SMOOTHING : coef_array(0 to 4) := (0.1, 0.2, 1.4, 0.2, 0.1);
  function dc_gain(c : coef_array) return real;
end package filter_params;

package body filter_params is
  function dc_gain(c : coef_array) return real is
    variable sum : real := 0.0;
  begin
    for i in c'range loop
      sum := sum + c(i);
    end loop;
    return sum;
  end function;
end package body filter_params;

use work.filter_params.all;

entity smoother is
end entity smoother;

architecture model of smoother is
  constant GAIN : real := dc_gain(SMOOTHING);
begin
end architecture model;
