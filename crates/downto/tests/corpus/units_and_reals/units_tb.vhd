library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use std.env.finish;
use work.units_pkg.all;

entity units_tb is
  generic (BAUD : positive := 9600);
end entity units_tb;

architecture sim of units_tb is
  constant CLK_FREQ : frequency := 48 MHz;

  -- Literal forms that all denote the same values.
  constant HALF_A : real := 0.5;
  constant HALF_B : real := 5.0E-1;
  constant HALF_C : real := 2#0.1#;
  constant HALF_D : real := 16#0.8#E0;
  constant BIG    : real := 1_024.0;
  constant BIG_B  : real := 2#1.0#E10;
  constant BIG_C  : real := 8#2000.0#;

  constant TRACE  : distance := 3 inch + 12 mm;
  constant DELAY  : time := propagation(TRACE);
  constant ATTEN  : real := to_linear(-6.0);
  constant RAIL   : voltage := 3 V + 300 mV;
  constant HALF_RAIL : voltage := scale(RAIL, 0.5);

  signal clk   : std_ulogic := '0';
  signal rst   : std_ulogic := '1';
  signal tick  : std_ulogic;
  signal count : unsigned(bits_for(divisor(CLK_FREQ, BAUD * 16)) - 1 downto 0);
begin
  assert HALF_A = HALF_B and HALF_B = HALF_C and HALF_C = HALF_D severity failure;
  assert BIG = BIG_B and BIG = BIG_C severity failure;
  assert distance'pos(1 inch) = 25_400_000 severity failure;
  assert distance'val(10_000_000) = 1 cm severity failure;
  assert frequency'image(CLK_FREQ) = "48000000 hz" severity warning;
  assert integer'value(" 42 ") = 42 severity failure;
  assert real'value("2.5e1") = 25.0 severity failure;
  assert time'value("15 ns") = 15_000 ps severity failure;
  assert abs (ATTEN - 0.501) < 1.0e-3 severity failure;
  assert HALF_RAIL = 1650 mV severity failure;
  assert gain_db'high = 60.0 and real(gain_db'low) = -120.0 severity failure;
  assert voltage'succ(0 uV) = 1 uV and voltage'pred(1 mV) = 999 uV severity failure;
  assert DELAY > 0 fs and DELAY < 1 ns
    report "propagation " & time'image(DELAY) severity failure;

  clk <= not clk after period_of(CLK_FREQ) / 2;

  dut : entity work.baud_gen
    generic map (CLK_FREQ => CLK_FREQ, BAUD => BAUD)
    port map (clk => clk, rst => rst, tick => tick, count => count);

  measure : process is
    variable first : time;
  begin
    wait for 3 * period_of(CLK_FREQ);
    rst <= '0';
    wait until tick = '1';
    first := now;
    wait until tick = '0';
    wait until tick = '1';
    assert abs (real((now - first) / 1 ps) - 1.0E12 / real(BAUD * 16)) / (1.0E12 / real(BAUD * 16))
           < rate_error(CLK_FREQ, BAUD * 16) + 1.0e-3
      report "tick spacing " & time'image(now - first) severity error;
    report "trace delay " & time'image(DELAY) & ", "
         & integer'image(cycles(CLK_FREQ, DELAY)) & " clock(s)";
    finish;
  end process measure;
end architecture sim;
