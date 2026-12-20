library ieee;
use ieee.std_logic_1164.all;

entity sat_adder is
  generic (WIDTH : positive := 8);
  port (
    a, b : in  integer range 0 to 2 ** WIDTH - 1;
    sum  : out integer range 0 to 2 ** WIDTH - 1;
    sat  : out std_ulogic
  );
end entity sat_adder;

architecture rtl of sat_adder is
  function saturate(value : natural; limit : natural) return natural is
  begin
    if value > limit then
      return limit;
    end if;
    return value;
  end function;
begin
  compute : process (all) is
    variable raw : natural;
  begin
    raw := a + b;
    sum <= saturate(raw, 2 ** WIDTH - 1);
    sat <= '1' when raw > limit else '0';
  end process compute;
end architecture rtl;
