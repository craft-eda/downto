-- Sweeps vectors around the circle at several radii and checks angle and
-- magnitude against math_real.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
library cordic_lib;
use cordic_lib.cordic_atan_pkg.all;
use work.angle_check;
use work.magnitude_check;

entity cordic_atan_tb is
  generic (
    WIDTH      : positive := 16;
    ITERATIONS : positive := 14;
    POINTS     : positive := 72
  );
end entity cordic_atan_tb;

architecture sim of cordic_atan_tb is
  constant PERIOD : time := 4 ns;
  constant FULL   : real := 2.0 ** (WIDTH - 1);
  constant LSB    : real := MATH_PI / FULL;
  constant RADII  : real_vector := (0.9, 0.5, 0.125);

  type vec_t is record
    x, y : integer;
  end record vec_t;
  type vec_array is array (natural range <>) of vec_t;

  function make_vectors return vec_array is
    variable v : vec_array(0 to RADII'length * POINTS - 1);
    variable k : natural := 0;
    variable a : real;
  begin
    for r in RADII'range loop
      for p in 0 to POINTS - 1 loop
        a := MATH_2_PI * (real(p) + 0.37) / real(POINTS) - MATH_PI;
        v(k) := (x => integer(round(RADII(r) * (FULL - 1.0) * cos(a))),
                 y => integer(round(RADII(r) * (FULL - 1.0) * sin(a))));
        k := k + 1;
      end loop;
    end loop;
    return v;
  end function make_vectors;

  constant VECTORS : vec_array := make_vectors;

  signal clk       : std_ulogic := '0';
  signal in_valid  : std_ulogic := '0';
  signal x_in      : signed(WIDTH - 1 downto 0) := (others => '0');
  signal y_in      : signed(WIDTH - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal magnitude : unsigned(WIDTH + 1 downto 0);
  signal angle     : signed(WIDTH - 1 downto 0);
  signal running   : boolean := true;
begin
  clk <= not clk after PERIOD / 2 when running;

  dut : entity cordic_lib.cordic_atan
    generic map (WIDTH => WIDTH, ITERATIONS => ITERATIONS)
    port map (clk => clk, in_valid => in_valid, x_in => x_in, y_in => y_in,
              out_valid => out_valid, magnitude => magnitude, angle => angle);

  source : process is
  begin
    for i in VECTORS'range loop
      wait until falling_edge(clk);
      x_in     <= to_signed(VECTORS(i).x, WIDTH);
      y_in     <= to_signed(VECTORS(i).y, WIDTH);
      in_valid <= '1';
    end loop;
    wait until falling_edge(clk);
    in_valid <= '0';
    wait;
  end process source;

  sink : process is
    constant GAIN    : real := cordic_gain(ITERATIONS);
    variable n       : natural := 0;
    variable want_a  : real;
    variable want_m  : real;
    variable worst   : real := 0.0;
    variable got_a   : real;
  begin
    while n < VECTORS'length loop
      wait until rising_edge(clk);
      next when out_valid /= '1';
      want_a := arctan(real(VECTORS(n).y), real(VECTORS(n).x));
      want_m := sqrt(real(VECTORS(n).x) ** 2 + real(VECTORS(n).y) ** 2) * GAIN;
      got_a  := real(to_integer(angle)) * LSB;
      angle_check.check(integer'image(n), got_a, want_a, real(ITERATIONS + 4) * LSB
                        + 2.0 * arctan(2.0 ** (1 - ITERATIONS)));
      magnitude_check.check(integer'image(n), real(to_integer(magnitude)), want_m,
                            real(ITERATIONS + 4) + want_m * 2.0 ** (2 - 2 * ITERATIONS));
      if abs (got_a - want_a) > worst and abs (got_a - want_a) < MATH_PI then
        worst := abs (got_a - want_a);
      end if;
      n := n + 1;
    end loop;
    report "worst angle error " & real'image(worst / LSB) & " lsb over "
           & integer'image(n) & " vectors";
    report "cordic_atan: PASS";
    running <= false;
    -- The clock stops after its pending edge.
    wait for PERIOD;
    std.env.finish;
  end process sink;
end architecture sim;
