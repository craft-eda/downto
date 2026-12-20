package stats_pkg is
  type running_stats is protected
    procedure add(x : integer);
    impure function mean return integer;
    impure function peak return integer;
  end protected running_stats;
end package stats_pkg;

package body stats_pkg is
  type running_stats is protected body
    variable total : integer := 0;
    variable count : natural := 0;
    variable max_x : integer := integer'low;

    procedure add(x : integer) is
    begin
      total := total + x;
      count := count + 1;
      if x > max_x then
        max_x := x;
      end if;
    end procedure;

    impure function mean return integer is
    begin
      if count = 0 then
        return 0;
      end if;
      return total / count;
    end function;
  end protected body running_stats;
end package body stats_pkg;
