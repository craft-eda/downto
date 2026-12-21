-- Unit checks of the fixed-point rounding and overflow modes, then a
-- DC-offset sine through the blocker and gain stage against a real-valued
-- model, and the wrapping integrator against modular integer arithmetic.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use ieee.fixed_float_types.all;
use ieee.fixed_pkg.all;
library cond_lib;
use cond_lib.fixed_types_pkg.all;
use std.env.finish;

entity fixed_filter_tb is
  generic (
    POLE_PERMILLE : positive range 1 to 999 := 990;
    GAIN_EIGHTHS  : natural := 20;
    SAMPLES : positive := 500
  );
end entity fixed_filter_tb;

architecture sim of fixed_filter_tb is
  constant POLE   : real := real(POLE_PERMILLE) / 1000.0;
  constant GAIN   : real := real(GAIN_EIGHTHS) / 8.0;
  constant PERIOD : time := 5 ns;

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal in_valid   : std_ulogic := '0';
  signal x          : sample_t := (others => '0');
  signal blk_valid  : std_ulogic;
  signal blk_y      : sample_t;
  signal gain_v     : gain_t := to_ufixed(GAIN, gain_t'high, gain_t'low);
  signal out_valid  : std_ulogic;
  signal y          : sample_t;
  signal clipped    : std_ulogic;
  signal int_x      : std_ulogic_vector(15 downto 0) := (others => '0');
  signal int_total  : std_ulogic_vector(15 downto 0);
  signal done       : boolean := false;
  signal chain_done : boolean := false;

  function input(n : natural) return real is
  begin
    return 0.3 + 0.45 * sin(MATH_2_PI * real(n) / 37.0);
  end function input;
begin
  clk <= not clk after PERIOD / 2 when not done;

  blocker : entity cond_lib.dc_blocker
    generic map (POLE => POLE)
    port map (clk => clk, rst => rst, in_valid => in_valid, x => x,
              out_valid => blk_valid, y => blk_y);

  amp : entity cond_lib.gain_stage
    port map (clk => clk, in_valid => blk_valid, x => blk_y, gain => gain_v,
              out_valid => out_valid, y => y, clipped => clipped);

  integ : entity cond_lib.wrap_integrator
    port map (clk => clk, rst => rst, en => in_valid, x => int_x, total => int_total);

  unit_checks : process is
    variable a : sfixed(3 downto -4);
    variable b : sfixed(1 downto -2);
    variable u : ufixed(2 downto -3);
  begin
    a := to_sfixed(5.6875, a);                       -- 0101.1011
    b := resize(a, b'high, b'low);                   -- saturates
    assert to_real(b) = 1.75 report "saturate: " & to_string(b) severity failure;
    b := resize(a, b'high, b'low, fixed_wrap, fixed_truncate);
    assert to_real(b) = 1.5 report "wrap/truncate: " & to_string(b) severity failure;
    a := to_sfixed(-2.40625, a);  -- a tie: rounds to even
    assert to_real(a) = -2.375 report "round: " & to_string(a) severity failure;
    u := to_ufixed(3.34, u);
    assert to_real(u) = 3.375 report "ufixed round: " & to_string(u) severity failure;
    assert to_string(to_sample(0.5)) = "0.100000000000000"
      report "image " & to_string(to_sample(0.5)) severity failure;
    report "fixed-point unit checks done";
    wait;
  end process unit_checks;

  drive : process is
  begin
    wait for 2 * PERIOD;
    wait until falling_edge(clk);
    rst <= '0';
    for n in 0 to SAMPLES - 1 loop
      wait until falling_edge(clk);
      x        <= to_sample(input(n));
      int_x    <= std_ulogic_vector(to_signed((n * 7919) mod 65536 - 32768, 16));
      in_valid <= '1';
    end loop;
    wait until falling_edge(clk);
    in_valid <= '0';
    wait;
  end process drive;

  check_chain : process is
    constant R     : real := to_real(to_sfixed(POLE, coef_t'high, coef_t'low));
    constant G     : real := to_real(to_ufixed(GAIN, gain_t'high, gain_t'low));
    variable xq    : real;
    variable x1    : real := 0.0;
    variable y1    : real := 0.0;
    variable want  : real;
    variable n     : natural := 0;
    variable clips : natural := 0;
    variable worst : real := 0.0;
  begin
    while n < SAMPLES loop
      wait until rising_edge(clk);
      if out_valid = '1' then
        xq   := to_real(to_sample(input(n)));
        y1   := quantise(xq - x1 + R * y1);
        x1   := xq;
        want := quantise(y1 * G);
        worst := realmax(worst, abs (to_real(y) - want));
        assert abs (to_real(y) - want) <= 8.0 * SAMPLE_LSB * G
          report "sample " & integer'image(n) & ": " & sample_image(y) & " expected "
                 & real'image(want)
          severity failure;
        if clipped = '1' then
          clips := clips + 1;
          assert abs to_real(y) >= SAMPLE_MAX - 8.0 * SAMPLE_LSB * G
            report "clip flag without clipping" severity failure;
        end if;
        n := n + 1;
      end if;
    end loop;
    report integer'image(n) & " samples, " & integer'image(clips) & " clipped, worst "
           & real'image(worst / SAMPLE_LSB) & " lsb";
    chain_done <= true;
    wait;
  end process check_chain;

  check_integrator : process is
    variable model : integer := 0;
    variable count : natural := 0;
  begin
    wait until rst = '0';
    loop
      wait until rising_edge(clk);
      if in_valid = '1' then
        model := (model + to_integer(signed(int_x)) + 32768) mod 65536 - 32768;
        count := count + 1;
      end if;
      wait until falling_edge(clk);
      assert to_integer(signed(int_total)) = model
        report "integrator " & integer'image(to_integer(signed(int_total))) & " vs "
               & integer'image(model)
        severity failure;
      exit when count = SAMPLES;
    end loop;
    wait for 10 * PERIOD;
    report "fixed_filter: PASS";
    done <= true;
    wait for PERIOD;
    assert chain_done report "check_chain did not finish" severity error;
    finish;
  end process check_integrator;
end architecture sim;
