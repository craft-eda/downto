package stats_pkg is
  procedure min_max(values : in integer_vector; lo, hi : out integer);
end package stats_pkg;

package body stats_pkg is
  procedure min_max(values : in integer_vector; lo, hi : out integer) is
    variable l : integer := integer'high;
    variable h : integer := integer'low;
  begin
    for i in values'range loop
      if values(i) < l then l := values(i); end if;
      if values(i) > h then h := values(i); end if;
    end loop;
    lo := l;
    hi := h;
  end procedure;
end package body stats_pkg;

use work.stats_pkg.all;

entity stats_check is
end entity stats_check;

architecture sim of stats_check is
begin
  check : process is
    variable lowest, highest : integer;
  begin
    min_max((7, -3, 12, 5), lowest, 0);
    assert lowest = -3 severity failure;
    wait;
  end process check;
end architecture sim;
