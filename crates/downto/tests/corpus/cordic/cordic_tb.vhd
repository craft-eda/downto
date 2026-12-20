library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use std.env.all;

library dsp_lib;
use dsp_lib.cordic_pkg.all;

entity cordic_tb is
  generic (
    WIDTH      : positive := 16;
    ITERATIONS : positive := 12
  );
end entity cordic_tb;

architecture sim of cordic_tb is
  constant STEPS : positive := 24;
  constant FULL  : real := 2.0 ** (WIDTH - 2);
  constant TOLERANCE : real := 8.0 * FULL * 2.0 ** (-ITERATIONS) + 4.0;

  signal clk       : std_ulogic := '0';
  signal valid_in  : std_ulogic := '0';
  signal valid_out : std_ulogic;
  signal angle     : signed(WIDTH - 1 downto 0) := (others => '0');
  signal cosine, sine : signed(WIDTH - 1 downto 0);
begin
  clk <= not clk after 4 ns;

  dut : entity dsp_lib.cordic
    generic map (WIDTH => WIDTH, ITERATIONS => ITERATIONS)
    port map (clk, valid_in, angle, valid_out, cosine, sine);

  drive : process is
  begin
    for k in 0 to STEPS - 1 loop
      wait until falling_edge(clk);
      valid_in <= '1';
      angle <= to_signed(to_brad(MATH_2_PI * real(k) / real(STEPS) - MATH_PI, WIDTH), WIDTH);
    end loop;
    wait until falling_edge(clk);
    valid_in <= '0';
    wait;
  end process drive;

  check : process is
    variable theta : real;
    variable seen  : natural := 0;
  begin
    while seen < STEPS loop
      wait until rising_edge(clk);
      if valid_out = '1' then
        theta := MATH_2_PI * real(seen) / real(STEPS) - MATH_PI;
        assert abs (real(to_integer(cosine)) - FULL * cos(theta)) <= TOLERANCE
          report "cos error at step " & integer'image(seen) severity error;
        assert abs (real(to_integer(sine)) - FULL * sin(theta)) <= TOLERANCE
          report "sin error at step " & integer'image(seen) severity error;
        seen := seen + 1;
      end if;
    end loop;
    report "checked " & integer'image(seen) & " angles";
    stop;
  end process check;
end architecture sim;
