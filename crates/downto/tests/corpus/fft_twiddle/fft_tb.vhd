library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_complex.all;
use std.env.finish;
use work.fft_pkg.all;

entity fft_tb is
  generic (
    POINTS  : positive     := 16;
    STYLE   : mult_style_t := four_mult;
    LATENCY : natural      := 1
  );
end entity fft_tb;

architecture sim of fft_tb is
  constant ADDR_BITS : natural := log2(POINTS) - 1;
  constant TABLE     : coef16_array := make_twiddles(POINTS, 16);

  function rev is new bit_reverse generic map (WIDTH => log2(POINTS));
  function larger is new pick generic map (elem_t => integer, better => ">");
  procedure order is new swap_if generic map (elem_t => natural);

  subtype word_t is coef_t(re(15 downto 0), im(15 downto 0));
  subtype wide_t is coef_t(re(16 downto 0), im(16 downto 0));

  signal clk        : std_ulogic := '0';
  signal addr       : unsigned(ADDR_BITS - 1 downto 0) := (others => '0');
  signal coef       : word_t;
  signal a, b       : word_t;
  signal sum, diff  : wide_t;
begin
  assert larger(3, -7) = 3 report "pick broken" severity failure;
  assert TABLE(0).re = to_signed(2 ** 15 - 1, 16) and TABLE(0).im = 0
    report "twiddle 0 must be one" severity failure;

  clk <= not clk after 5 ns;

  rom : entity work.twiddle_rom
    generic map (POINTS => POINTS, BITS => 16)
    port map (clk => clk, addr => addr, coef => coef);

  bfly : entity work.butterfly
    generic map (DATA_BITS => 16, COEF_W => 16, STYLE => STYLE, LATENCY => LATENCY)
    port map (clk => clk, a => a, b => b, w => coef, sum => sum, diff => diff);

  stimulus : process is
    variable lo, hi : natural;
    variable expect : complex;
    variable seen   : bit_vector(0 to POINTS - 1) := (others => '0');
  begin
    for i in seen'range loop
      assert seen(rev(i)) = '0' report "bit reversal is not a permutation" severity failure;
      seen(rev(i)) := '1';
    end loop;
    assert rev(1) = POINTS / 2 report "bit reversal broken" severity failure;
    lo := POINTS - 1;
    hi := 1;
    order(lo > hi, lo, hi);
    assert lo = 1 and hi = POINTS - 1 severity failure;
    a <= (re => to_signed(1000, 16), im => to_signed(-500, 16));
    b <= (re => to_signed(2000, 16), im => to_signed(300, 16));
    for k in 0 to POINTS / 2 - 1 loop
      addr <= to_unsigned(k, ADDR_BITS);
      wait until rising_edge(clk);
      wait until rising_edge(clk);
      for i in 1 to LATENCY loop
        wait until rising_edge(clk);
      end loop;
      wait for 1 ns;
      expect := complex'(1000.0, -500.0) + twiddle(k, POINTS) * complex'(2000.0, 300.0);
      assert abs (real(to_integer(sum.re)) - expect.re) < 4.0
        and abs (real(to_integer(sum.im)) - expect.im) < 4.0
        report "butterfly sum mismatch at k=" & integer'image(k) severity error;
    end loop;
    finish;
  end process stimulus;
end architecture sim;
