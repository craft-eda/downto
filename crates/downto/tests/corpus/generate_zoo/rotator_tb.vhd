library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.gen_pkg.all;

entity rotator_tb is
  generic (
    WIDTH : positive := 16;
    LANES : positive := 4
  );
end entity rotator_tb;

architecture sim of rotator_tb is
  constant AMOUNT_BITS : natural := clog2(WIDTH);
  subtype word is std_ulogic_vector(WIDTH - 1 downto 0);
  type result_array is array (shifter_kind) of word;

  signal clk     : std_ulogic := '0';
  signal data    : word;
  signal amount  : unsigned(AMOUNT_BITS - 1 downto 0);
  signal results : result_array;

  signal lane_in  : std_ulogic_vector(total_width(LANES, 4) - 1 downto 0) := (others => '0');
  signal lane_out : std_ulogic_vector(lane_in'range);
  signal lane_sum : std_ulogic;
begin
  kinds : for k in shifter_kind generate
    dut : entity work.rotator
      generic map (WIDTH => WIDTH, KIND => k)
      port map (clk => clk, data => data, amount => amount, result => results(k));
  end generate kinds;

  lane_bank : entity work.lane_array
    generic map (LANES => LANES, BASE_WIDTH => 4)
    port map (clk, lane_in, unsigned'(x"03"), lane_out, lane_sum);

  stimulus : process is
    variable pattern : unsigned(WIDTH - 1 downto 0) := to_unsigned(16#1D#, WIDTH);
  begin
    for trial in 0 to 3 loop
      for n in 0 to WIDTH - 1 loop
        data   <= std_ulogic_vector(pattern);
        amount <= to_unsigned(n, AMOUNT_BITS);
        wait for 1 ns;
        assert results(LOGARITHMIC) = results(BARREL)
          report "mismatch at amount " & integer'image(n) severity error;
        assert unsigned(results(LOGARITHMIC)) = rotate_left(pattern, n)
          report "wrong rotation at amount " & integer'image(n) severity error;
        assert results(BYPASS) = data severity error;
      end loop;
      pattern := pattern(WIDTH - 2 downto 0) & (pattern(WIDTH - 1) xor pattern(0));
    end loop;
    finish;
  end process stimulus;
end architecture sim;
