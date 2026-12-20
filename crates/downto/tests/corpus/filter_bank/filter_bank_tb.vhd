library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.bank_pkg.all;

entity filter_bank_tb is
  generic (BANDS : positive := 4; WIDTH : positive := 16);
end entity filter_bank_tb;

architecture sim of filter_bank_tb is
  constant STEP : signed(WIDTH - 1 downto 0) := to_signed(2 ** (WIDTH - 2), WIDTH);

  signal clk      : std_ulogic := '0';
  signal x        : signed(WIDTH - 1 downto 0) := (others => '0');
  signal y_fast   : sample_array(0 to BANDS - 1)(WIDTH - 1 downto 0);
  signal y_small  : sample_array(0 to BANDS - 1)(WIDTH - 1 downto 0);
  signal y_clip   : sample_array(0 to BANDS - 1)(WIDTH - 1 downto 0);
begin
  clk <= not clk after 5 ns;

  fast_bank : configuration work.bank_fast_cfg
    generic map (BANDS => BANDS, WIDTH => WIDTH, STYLE => fast)
    port map (clk => clk, x => x, y => y_fast);

  small_bank : configuration work.bank_small_cfg
    generic map (BANDS => BANDS, WIDTH => WIDTH, STYLE => small, SATURATE => true)
    port map (clk => clk, x => x, y => y_small);

  clip_bank : configuration work.bank_small_cfg
    generic map (BANDS => BANDS, WIDTH => WIDTH, STYLE => small, CLIP_BITS => 4)
    port map (clk => clk, x => x, y => y_clip);

  stimulus : process is
    constant SETTLE : natural := 8 * 2 ** (BANDS + 1);
  begin
    wait until rising_edge(clk);
    x <= STEP;
    for i in 1 to SETTLE loop
      wait until rising_edge(clk);
    end loop;
    for b in 0 to BANDS - 1 loop
      assert abs (y_fast(b) - STEP) <= 2 ** shift_for(b)
        report "fast band " & integer'image(b) & " = " & integer'image(to_integer(y_fast(b)))
        severity error;
      assert abs (y_small(b) - y_fast(b)) <= 2 ** shift_for(b)
        report "architectures disagree in band " & integer'image(b) severity error;
      assert y_clip(b)(3 downto 0) = "0000" severity error;
    end loop;
    finish;
  end process stimulus;
end architecture sim;
