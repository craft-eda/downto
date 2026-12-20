library ieee;
use ieee.std_logic_1164.all;

package scoreboard_pkg is
  type stats_t is record
    sent     : natural;
    received : natural;
    dropped  : natural;
  end record stats_t;
  shared variable stats : stats_t;
  function loss_percent(s : stats_t) return natural;
end package scoreboard_pkg;

package body scoreboard_pkg is
  function loss_percent(s : stats_t) return natural is
  begin
    if s.sent = 0 then
      return 0;
    end if;
    return (s.dropped * 100) / s.sent;
  end function;
end package body scoreboard_pkg;
