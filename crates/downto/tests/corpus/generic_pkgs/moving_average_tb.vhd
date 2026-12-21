library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library dsp;
use std.env.finish;

entity moving_average_tb is
  generic (
    SAMPLE_BITS : positive := 12;
    TAPS        : positive := 8
  );
end entity moving_average_tb;

architecture sim of moving_average_tb is
  function identity(i : integer) return integer is
  begin
    return i;
  end function;

  package int_acc is new dsp.accumulator_pkg
    generic map (sample_t => integer, acc_t => integer, widen => identity);

  constant STEP : integer := 2 ** (SAMPLE_BITS - 4);
  signal clk      : std_ulogic := '0';
  signal rst      : std_ulogic := '1';
  signal valid_in : std_ulogic := '0';
  signal sample   : signed(SAMPLE_BITS - 1 downto 0) := (others => '0');
  signal valid    : std_ulogic;
  signal average  : signed(SAMPLE_BITS - 1 downto 0);
  signal done     : boolean := false;
begin
  clk <= not clk after 5 ns when not done;

  dut : entity work.moving_average
    generic map (SAMPLE_BITS => SAMPLE_BITS, TAPS => TAPS)
    port map (
      clk => clk, rst => rst, valid_in => valid_in,
      sample => sample, valid => valid, average => average
    );

  stimulus : process is
    type history_t is array (0 to TAPS - 1) of integer;
    variable history  : history_t := (others => 0);
    variable expected : integer := 0;
    variable value    : integer;
  begin
    wait until rising_edge(clk);
    rst <= '0';
    for i in 1 to 4 * TAPS loop
      value := (i mod 5) * STEP - 2 * STEP;
      expected := int_acc.update(expected, value, history(i mod TAPS));
      history(i mod TAPS) := value;
      sample <= to_signed(value, SAMPLE_BITS);
      valid_in <= '1';
      wait until rising_edge(clk);
      valid_in <= '0';
      wait until rising_edge(clk);
      if i >= TAPS then
        assert valid = '1' report "window should be full" severity error;
        assert abs (to_integer(average) - expected / TAPS) <= 1
          report "average " & integer'image(to_integer(average)) &
                 " expected " & integer'image(expected / TAPS)
          severity error;
      end if;
    end loop;
    done <= true;
    wait for 10 ns;
    report "generic_pkgs: PASS";
    finish;
  end process stimulus;
end architecture sim;
