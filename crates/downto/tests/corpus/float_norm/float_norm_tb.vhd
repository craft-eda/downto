-- Compares the hand-written converter with float_pkg's to_float on edge
-- cases and pseudo-random integers, classifies special values both ways,
-- and checks the float_pkg scaler against real arithmetic.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use ieee.fixed_float_types.all;
use ieee.float_pkg.all;
library fp_lib;
use fp_lib.fp_fields_pkg.all;
use std.env.finish;

entity float_norm_tb is
  generic (
    IN_BITS : positive := 32;
    RANDOM  : positive := 300
  );
end entity float_norm_tb;

architecture sim of float_norm_tb is
  constant PERIOD : time := 2 ns;
  constant EDGES : integer_vector := (0, 1, -1, 2, 3, 7, 255, -256, 16777215, 16777216,
                                      16777217, 16777219, -16777217, 33554435, 2147483647,
                                      -2147483647, 1073741825, 123456789);

  signal clk       : std_ulogic := '0';
  signal in_valid  : std_ulogic := '0';
  signal x         : signed(IN_BITS - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic;
  signal word      : word_t;
  signal done      : boolean := false;
  signal compared  : boolean := false;

  signal s_rst, s_valid, s_out_valid : std_ulogic := '0';
  signal s_x, s_gain, s_offset, s_y, s_energy : float32;

  function fits(v : integer) return boolean is
  begin
    return IN_BITS >= 32 or (v < 2 ** (IN_BITS - 1) and v >= -2 ** (IN_BITS - 1));
  end function fits;

  function value(i : natural) return integer is
    variable seed : integer;
  begin
    if i <= EDGES'high then
      seed := EDGES(i) when fits(EDGES(i)) else 0;
      return seed;
    end if;
    seed := (i * 1664525 + 1013904223) mod 2 ** 30;
    if IN_BITS < 31 then
      seed := seed mod 2 ** (IN_BITS - 1);
    end if;
    with i mod 2 select seed :=
      seed  when 0,
      -seed when others;
    return seed;
  end function value;
begin
  clk <= not clk after PERIOD / 2 when not done;

  conv : entity fp_lib.int_to_float
    generic map (IN_BITS => IN_BITS)
    port map (clk => clk, in_valid => in_valid, x => x, out_valid => out_valid, word => word);

  scaler : entity work.float_scaler
    port map (clk => clk, rst => s_rst, in_valid => s_valid, x => s_x, gain => s_gain,
              offset => s_offset, out_valid => s_out_valid, y => s_y, energy => s_energy);

  classes : process is
    type case_t is record
      bits  : word_t;
      class : valid_fpstate;
    end record case_t;
    type case_array is array (positive range <>) of case_t;
    constant CASES : case_array := (
      (x"7F800000", pos_inf), (x"FF800000", neg_inf), (x"7FC00001", nan),
      (x"7F800001", quiet_nan), (x"00000000", pos_zero), (x"80000000", neg_zero),
      (x"00000010", pos_denormal), (x"80400000", neg_denormal), (x"3F800000", pos_normal),
      (x"C0490FDB", neg_normal));
    variable f : float32;
  begin
    for i in CASES'range loop
      f := to_float(CASES(i).bits, f);
      assert classify(CASES(i).bits) = CASES(i).class
        report "classify " & to_hstring(CASES(i).bits) & " gave "
               & valid_fpstate'image(classify(CASES(i).bits))
        severity failure;
      assert classfp(f) = CASES(i).class
        report "classfp " & to_hstring(CASES(i).bits) & " gave " & valid_fpstate'image(classfp(f))
        severity failure;
    end loop;
    report "classification agrees on " & integer'image(CASES'length) & " patterns";
    wait;
  end process classes;

  feed : process is
  begin
    for i in 0 to EDGES'length + RANDOM - 1 loop
      wait until falling_edge(clk);
      x        <= to_signed(value(i), IN_BITS);
      in_valid <= '1';
    end loop;
    wait until falling_edge(clk);
    in_valid <= '0';
    wait;
  end process feed;

  compare : process is
    variable n    : natural := 0;
    variable want : float32;
    variable exact : natural := 0;
  begin
    while n < EDGES'length + RANDOM loop
      wait until rising_edge(clk);
      next when out_valid /= '1';
      want := to_float(value(n), want);
      assert word = to_slv(want)
        report "value " & integer'image(value(n)) & ": got " & describe(word) & ", float_pkg "
               & describe(to_slv(want))
        severity failure;
      if to_real(want) = real(value(n)) then
        exact := exact + 1;
      end if;
      n := n + 1;
    end loop;
    report integer'image(n) & " conversions, " & integer'image(exact) & " exact";
    compared <= true;
    wait;
  end process compare;

  scaling : process is
    constant G : real := 0.75;
    constant B : real := -1.5;
    variable sum_sq : real := 0.0;
    variable xr, yr : real;
  begin
    s_gain   <= to_float(G, s_gain);
    s_offset <= to_float(B, s_offset);
    s_rst    <= '1';
    wait until falling_edge(clk);
    s_rst <= '0';
    for i in 1 to 40 loop
      xr := real(i) * 0.25 - 4.0;
      s_x     <= to_float(xr, s_x);
      s_valid <= '1';
      wait until rising_edge(clk);
      wait until falling_edge(clk);
      yr := xr * G + B;
      sum_sq := sum_sq + yr * yr;
      assert to_real(s_y) = yr
        report "scaler " & real'image(to_real(s_y)) & " vs " & real'image(yr) severity failure;
      assert abs (to_real(s_energy) - sum_sq) <= 1.0e-5 * sum_sq
        report "energy " & real'image(to_real(s_energy)) & " vs " & real'image(sum_sq)
        severity failure;
    end loop;
    s_valid <= '0';
    wait until falling_edge(clk);
    wait until in_valid = '0' and out_valid = '0';
    wait for 4 * PERIOD;
    report "float_norm: PASS";
    done <= true;
    wait for PERIOD;
    assert compared report "compare did not finish" severity error;
    finish;
  end process scaling;
end architecture sim;
