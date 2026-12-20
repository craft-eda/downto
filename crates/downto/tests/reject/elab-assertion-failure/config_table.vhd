library ieee;
use ieee.std_logic_1164.all;

package timer_plan is
  type timer_cfg is record
    name    : string(1 to 4);
    divider : positive;
    enable  : boolean;
  end record;
  type timer_table is array (natural range <>) of timer_cfg;
  function validated(t : timer_table; clock_hz : positive) return timer_table;
end package timer_plan;

package body timer_plan is
  function validated(t : timer_table; clock_hz : positive) return timer_table is
  begin
    for i in t'range loop
      assert not t(i).enable or t(i).divider <= clock_hz
        report "timer " & t(i).name & " divides below 1 Hz" severity failure;
    end loop;
    return t;
  end function;
end package body timer_plan;

library ieee;
use ieee.std_logic_1164.all;
use work.timer_plan.all;

entity timer_block is
  generic (CLOCK_HZ : positive := 1_000_000);
  port (clk : in std_ulogic; ticks : out std_ulogic_vector(2 downto 0));
end entity timer_block;

architecture rtl of timer_block is
  constant TIMERS : timer_table := validated((
    ("sys ", 1_000,      true),
    ("rtc ", 10_000_000, true),
    ("dbg ", 50,         false)), CLOCK_HZ);
begin
  ticks <= (others => '0');
end architecture rtl;
