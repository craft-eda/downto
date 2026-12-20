package math_attrs is
  attribute latency : natural;
  function mac(acc, a, b : integer) return integer;
  function mac(acc, a, b : real) return real;
  attribute latency of mac [integer, integer return integer] : function is 3;
end package math_attrs;

package body math_attrs is
  function mac(acc, a, b : integer) return integer is
  begin
    return acc + a * b;
  end function;

  function mac(acc, a, b : real) return real is
  begin
    return acc + a * b;
  end function;
end package body math_attrs;

use work.math_attrs.all;

entity dot_step is
  port (acc, a, b : in integer; result : out integer);
end entity dot_step;

architecture rtl of dot_step is
begin
  result <= mac(acc, a, b);
end architecture rtl;
