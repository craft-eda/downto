package stats_pkg is
  type latency_stats is protected
    procedure sample(cycles : natural);
    procedure clear;
    impure function mean return natural;
  end protected latency_stats;
end package stats_pkg;

package body stats_pkg is
  type latency_stats is protected body
    variable sum, count : natural := 0;
    procedure sample(cycles : natural) is
    begin
      sum := sum + cycles;
      count := count + 1;
    end procedure;
    procedure clear is
    begin
      sum := 0;
      count := 0;
    end procedure;
    impure function mean return natural is
    begin
      if count = 0 then
        return 0;
      end if;
      return sum / count;
    end function;
  end protected body latency_stats;
end package body stats_pkg;

use work.stats_pkg.all;

entity latency_probe is
  port (start, stop : in bit);
end entity latency_probe;

architecture sim of latency_probe is
  shared variable stats : latency_stats;
begin
  measure : process is
    variable t0 : time;
  begin
    stats.reset;
    loop
      wait until start = '1';
      t0 := now;
      wait until stop = '1';
      stats.sample((now - t0) / 10 ns);
    end loop;
  end process measure;
end architecture sim;
