library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package pwm_pkg is
  function cycles(duration, clock : time) return natural;
  function cycles_ceil(duration, clock : time) return natural;
  function bits_for(n : natural) return positive;
end package pwm_pkg;

package body pwm_pkg is
  function cycles(duration, clock : time) return natural is
  begin
    return duration / clock;
  end function;

  function cycles_ceil(duration, clock : time) return natural is
  begin
    return (duration + clock - 1 fs) / clock;
  end function;

  function bits_for(n : natural) return positive is
    variable bits : positive := 1;
  begin
    while 2 ** bits <= n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function;
end package body pwm_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.pwm_pkg.all;

entity pwm_core is
  generic (
    CLK_PERIOD : time := 10 ns;
    PWM_PERIOD : time := 2 us;
    DEAD_TIME  : time := 45 ns
  );
  port (
    clk, rst : in  std_ulogic;
    duty     : in  unsigned(bits_for(cycles(PWM_PERIOD, CLK_PERIOD)) - 1 downto 0);
    high_on  : out std_ulogic;
    low_on   : out std_ulogic;
    sync     : out std_ulogic
  );
end entity pwm_core;

architecture rtl of pwm_core is
  constant TOP  : natural := cycles(PWM_PERIOD, CLK_PERIOD) - 1;
  constant DEAD : natural := cycles_ceil(DEAD_TIME, CLK_PERIOD);
  constant W    : positive := duty'length;

  signal counter : unsigned(W - 1 downto 0) := (others => '0');
  signal raw     : std_ulogic;
  signal delayed : std_ulogic_vector(DEAD downto 0);
begin
  assert DEAD < TOP / 4 report "dead time too large for the PWM period" severity failure;
  assert PWM_PERIOD mod CLK_PERIOD = 0 fs report "PWM period not a clock multiple" severity warning;

  count : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' or counter = TOP then
        counter <= (others => '0');
      else
        counter <= counter + 1;
      end if;
    end if;
  end process count;

  compare : process (all) is
  begin
    raw  <= '1' when counter < duty else '0';
    sync <= '1' when counter = 0 else '0';
  end process compare;

  delayed(0) <= raw;
  dead_line : process (clk) is
  begin
    if rising_edge(clk) then
      delayed(DEAD downto 1) <= delayed(DEAD - 1 downto 0);
    end if;
  end process dead_line;

  high_on <= raw and delayed(DEAD);
  low_on  <= not raw and not delayed(DEAD);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity gate_driver is
  generic (
    PROPAGATION : time := 12 ns;
    MIN_PULSE   : time := 5 ns
  );
  port (
    command : in  std_ulogic;
    gate    : out std_ulogic;
    echo    : out std_ulogic
  );
end entity gate_driver;

architecture behavioural of gate_driver is
begin
  gate <= reject MIN_PULSE inertial command after PROPAGATION;
  echo <= transport command after 2 * PROPAGATION;
end architecture behavioural;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.pwm_pkg.all;

entity pwm_tb is
  generic (
    DUTY_PERCENT : natural := 30;
    CLK_MHZ      : positive := 100
  );
end entity pwm_tb;

architecture sim of pwm_tb is
  constant CLK_PERIOD : time := 1 us / CLK_MHZ;
  constant PWM_PERIOD : time := 200 * CLK_PERIOD;
  constant DEAD_TIME  : time := 3 * CLK_PERIOD;
  constant W          : positive := bits_for(cycles(PWM_PERIOD, CLK_PERIOD));

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal duty      : unsigned(W - 1 downto 0);
  signal high_on   : std_ulogic;
  signal low_on    : std_ulogic;
  signal sync      : std_ulogic;
  signal high_gate : std_ulogic;
  signal low_gate  : std_ulogic;
  signal echo      : std_ulogic_vector(1 downto 0);
  signal running   : boolean := true;
begin
  clock : process is
  begin
    while running loop
      clk <= '1', '0' after CLK_PERIOD / 2;
      wait for CLK_PERIOD;
    end loop;
    wait;
  end process clock;

  duty <= to_unsigned(cycles(PWM_PERIOD, CLK_PERIOD) * DUTY_PERCENT / 100, W);
  rst  <= '0' after 5 * CLK_PERIOD;

  dut : entity work.pwm_core
    generic map (CLK_PERIOD => CLK_PERIOD, PWM_PERIOD => PWM_PERIOD, DEAD_TIME => DEAD_TIME)
    port map (clk => clk, rst => rst, duty => duty, high_on => high_on, low_on => low_on, sync => sync);

  high_driver : entity work.gate_driver
    port map (command => high_on, gate => high_gate, echo => echo(1));

  low_driver : entity work.gate_driver
    generic map (PROPAGATION => 15 ns)
    port map (command => low_on, gate => low_gate, echo => echo(0));

  shoot_through : process (high_gate, low_gate) is
  begin
    assert not (high_gate = '1' and low_gate = '1') report "both gates on" severity failure;
  end process shoot_through;

  measure : process is
    variable rise, fall : time;
    variable on_time    : time;
    constant EXPECTED   : time := PWM_PERIOD * DUTY_PERCENT / 100 - DEAD_TIME;
  begin
    wait until rst = '0';
    wait on sync until sync = '1' for 2 * PWM_PERIOD;
    wait until high_on = '1' for PWM_PERIOD;
    rise := now;
    wait until high_on = '0';
    fall := now;
    on_time := fall - rise;
    assert abs (on_time - EXPECTED) <= CLK_PERIOD
      report "on time " & time'image(on_time) & " expected " & time'image(EXPECTED)
      severity error;
    wait on echo;
    assert echo'last_event = 0 fs severity note;
    wait for PWM_PERIOD;
    running <= false;
    finish;
  end process measure;
end architecture sim;
