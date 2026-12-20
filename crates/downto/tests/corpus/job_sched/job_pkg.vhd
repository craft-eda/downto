library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package job_pkg is
  type job_t is record
    priority : natural range 0 to 7;
    id       : natural range 0 to 255;
    arrival  : natural;
  end record;

  constant NO_JOB : job_t := (priority => 0, id => 0, arrival => natural'high);

  function urgent_first(a, b : job_t) return boolean;

  function rank generic (LEVELS : positive) parameter (job : job_t) return natural;
end package job_pkg;

package body job_pkg is
  function urgent_first(a, b : job_t) return boolean is
  begin
    if a.priority /= b.priority then
      return a.priority > b.priority;
    end if;
    return a.arrival < b.arrival;
  end function;

  function rank generic (LEVELS : positive) parameter (job : job_t) return natural is
  begin
    return (LEVELS - 1 - job.priority) * 256 + job.id;
  end function;
end package body job_pkg;

library work;
use work.job_pkg.all;

package job_queue_pkg is new work.prio_queue_pkg
  generic map (item_t => job_t, before => urgent_first, CAPACITY => 16, EMPTY => NO_JOB);
