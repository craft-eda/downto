library ieee;
use ieee.std_logic_1164.all;

entity bus_monitor_tb is
  generic (BEATS : positive := 16);
end entity bus_monitor_tb;

architecture sim of bus_monitor_tb is
  type counter_t is protected
    procedure bump;
    impure function value return natural;
  end protected counter_t;
  type counter_t is protected body
    variable n : natural := 0;
    procedure bump is begin n := n + 1; end procedure;
    impure function value return natural is begin return n; end function;
  end protected body counter_t;

  shared variable beats_seen : counter_t;
  shared variable errors : natural := 0;
  signal clk : std_ulogic := '0';
begin
  clk <= not clk after 5 ns;

  watch : process is
  begin
    for i in 1 to BEATS loop
      wait until rising_edge(clk);
      beats_seen.bump;
    end loop;
    assert beats_seen.value = BEATS severity failure;
    wait;
  end process watch;
end architecture sim;
