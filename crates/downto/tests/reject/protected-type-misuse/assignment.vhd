package acc_pkg is
  type accumulator is protected
    procedure add(value : integer);
    impure function total return integer;
  end protected accumulator;
end package acc_pkg;

package body acc_pkg is
  type accumulator is protected body
    variable sum : integer := 0;
    procedure add(value : integer) is
    begin
      sum := sum + value;
    end procedure;
    impure function total return integer is
    begin
      return sum;
    end function;
  end protected body accumulator;
end package body acc_pkg;

use work.acc_pkg.all;

entity energy_meter is
end entity energy_meter;

architecture sim of energy_meter is
  shared variable lane_a, lane_b : accumulator;
begin
  integrate : process is
  begin
    for i in 1 to 8 loop
      lane_a.add(i);
      lane_b.add(2 * i);
    end loop;
    lane_a := lane_b;
    report "energy " & integer'image(lane_a.total);
    wait;
  end process integrate;
end architecture sim;
