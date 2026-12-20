package gamma is
  type lut_t is array (0 to 7) of natural;
  constant CURVE : lut_t := (0, 3, 9, 20, 36, 57, 84, 116);
  function scaled(points : positive) return natural;
end package gamma;

package body gamma is
  function scaled(points : positive) return natural is
    variable sum : natural := 0;
  begin
    for i in 0 to points - 1 loop
      sum := sum + CURVE(i);
    end loop;
    return sum;
  end function;
end package body gamma;

library ieee;
use ieee.std_logic_1164.all;
use work.gamma.all;

entity gamma_unit is
  generic (POINTS : positive := 9);
  port (clk : in std_ulogic; level : out natural);
end entity gamma_unit;

architecture rtl of gamma_unit is
  constant TOTAL : natural := scaled(POINTS);
begin
  level <= TOTAL / POINTS when rising_edge(clk);
end architecture rtl;
