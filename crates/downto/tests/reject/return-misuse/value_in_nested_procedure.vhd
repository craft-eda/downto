library ieee;
use ieee.std_logic_1164.all;

entity min_finder is
  generic (COUNT : positive := 8);
  port (
    values : in  integer_vector(0 to COUNT - 1);
    least  : out integer
  );
end entity min_finder;

architecture behav of min_finder is
  function minimum_of(v : integer_vector) return integer is
    variable best : integer := integer'high;

    procedure consider(x : integer) is
    begin
      if x >= best then
        return best;
      end if;
      best := x;
    end procedure;
  begin
    for i in v'range loop
      consider(v(i));
    end loop;
    return best;
  end function;
begin
  least <= minimum_of(values);
end architecture behav;
