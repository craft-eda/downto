package counter_pkg is
  type event_counter is protected
    procedure bump;
    impure function total return natural;
  end protected event_counter;
end package counter_pkg;

package body counter_pkg is
  type event_counter is protected body
    variable count : natural := 0;
    procedure bump is
    begin
      count := count + 1;
    end procedure;
    impure function total return natural is
    begin
      return count;
    end function;
  end protected body event_counter;
end package body counter_pkg;

use work.counter_pkg.all;

entity irq_monitor is
  port (irq : in bit);
end entity irq_monitor;

architecture sim of irq_monitor is
  signal edges : event_counter;
begin
  count_edges : process (irq) is
  begin
    if irq = '1' then
      edges.bump;
    end if;
  end process count_edges;
end architecture sim;
