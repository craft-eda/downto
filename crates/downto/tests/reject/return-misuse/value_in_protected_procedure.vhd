package stats_pkg is
  type running_stats is protected
    procedure add(sample : integer);
    impure function mean return integer;
    impure function peak return integer;
  end protected running_stats;
end package stats_pkg;

package body stats_pkg is
  type running_stats is protected body
    variable total : integer := 0;
    variable count : natural := 0;
    variable best  : integer := integer'low;

    procedure add(sample : integer) is
    begin
      total := total + sample;
      count := count + 1;
      if sample <= best then
        return count;
      end if;
      best := sample;
    end procedure;

    impure function mean return integer is
    begin
      return total / count;
    end function;

    impure function peak return integer is
    begin
      return best;
    end function;
  end protected body running_stats;
end package body stats_pkg;
