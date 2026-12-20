package fir_model is
  type coeff_array is array (natural range <>) of real;
  type sample_array is array (natural range <>) of integer;

  function filter(coeffs : coeff_array; samples : sample_array) return integer;
end package fir_model;

package body fir_model is
  function filter(coeffs : coeff_array; samples : sample_array) return integer is
    variable acc : integer := 0;
  begin
    assert coeffs'length = samples'length report "tap count mismatch" severity failure;
    for i in 0 to coeffs'length - 1 loop
      acc := acc + coeffs(coeffs'low + i) * samples(samples'low + i);
    end loop;
    return acc;
  end function;
end package body fir_model;

use work.fir_model.all;

entity fir_check is
end entity fir_check;

architecture sim of fir_check is
  constant OUT0 : integer := filter((0.25, 0.5, 0.25), (4, 8, 4));
begin
end architecture sim;
