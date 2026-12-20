use std.textio.all;

entity coeff_loader is
  generic (TAPS : positive := 4);
end entity coeff_loader;

architecture sim of coeff_loader is
  type coeff_array is array (0 to TAPS - 1) of integer;

  function load_coefficients return coeff_array is
    file source : text open read_mode is "coeffs.txt";
    variable l : line;
    variable c : coeff_array := (others => 0);
  begin
    for i in c'range loop
      exit when endfile(source);
      readline(source, l);
      read(l, c(i));
    end loop;
    return c;
  end function;
begin
  show : process is
    variable taps : coeff_array;
  begin
    taps := load_coefficients;
    report "first tap " & integer'image(taps(0));
    wait;
  end process show;
end architecture sim;
