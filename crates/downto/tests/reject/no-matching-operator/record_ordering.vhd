package sched_pkg is
  type job_t is record
    prio  : natural range 0 to 7;
    ident : natural;
  end record;
  type job_array is array (natural range <>) of job_t;

  function pick(jobs : job_array) return natural;
end package sched_pkg;

package body sched_pkg is
  function pick(jobs : job_array) return natural is
    variable best : natural := jobs'low;
  begin
    for i in jobs'range loop
      if jobs(best) < jobs(i) then
        best := i;
      end if;
    end loop;
    return jobs(best).ident;
  end function;
end package body sched_pkg;

use work.sched_pkg.all;

entity sched_check is
end entity sched_check;

architecture sim of sched_check is
  constant WINNER : natural := pick(((1, 10), (5, 11), (3, 12)));
begin
  assert WINNER = 11 severity failure;
end architecture sim;
