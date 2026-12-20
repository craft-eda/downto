library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use std.env.finish;
use work.sine_pkg.all;

entity sine_rom_tb is
  generic (ADDR_BITS : positive := 8; DATA_BITS : positive := 10);
end entity sine_rom_tb;

architecture sim of sine_rom_tb is
  constant QUARTER : sample_table := quarter_wave(ADDR_BITS, DATA_BITS);
  constant PREVIEW : string := table_image(QUARTER, 4);

  signal clk    : std_ulogic := '0';
  signal phase  : unsigned(ADDR_BITS - 1 downto 0) := (others => '0');
  signal sample : signed(DATA_BITS - 1 downto 0);
begin
  clk <= not clk after 5 ns;

  dut : entity work.sine_rom
    generic map (ADDR_BITS => ADDR_BITS, DATA_BITS => DATA_BITS)
    port map (clk => clk, phase => phase, sample => sample);

  sweep : process is
    constant PERIOD : positive := 2 ** ADDR_BITS;
    constant HALF   : positive := PERIOD / 2;
    type wave_t is array (0 to PERIOD - 1) of integer;
    variable seen  : wave_t;
    variable ideal : real;
    variable worst : real := 0.0;
  begin
    report "table starts " & PREVIEW;
    for p in 0 to 2 ** ADDR_BITS - 1 loop
      phase <= to_unsigned(p, ADDR_BITS);
      wait until rising_edge(clk);
      wait for 1 ns;
      ideal := (2.0 ** (DATA_BITS - 1) - 1.0)
               * sin(MATH_2_PI * (real(p) + 0.5) / 2.0 ** ADDR_BITS);
      worst := realmax(worst, abs (real(to_integer(sample)) - ideal));
      seen(p) := to_integer(sample);
    end loop;
    assert worst <= 0.5 + 1.0e-6
      report "worst error " & real'image(worst) severity error;
    for p in 0 to HALF - 1 loop
      assert seen(p) = -seen(p + HALF) report "odd symmetry broken" severity error;
      assert seen(p) = seen(HALF - 1 - p) report "even symmetry broken" severity error;
    end loop;
    finish;
  end process sweep;
end architecture sim;
