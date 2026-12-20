library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.afe_pkg.all;

entity afe_tb is
  generic (CHANNELS : positive := 4);
end entity afe_tb;

architecture sim of afe_tb is
  constant FULL_SCALE : voltage := 2500 mV;
  signal clk       : std_ulogic := '0';
  signal enable    : std_ulogic := '0';
  signal mode_bits : std_ulogic_vector(2 downto 0) := "000";
  signal samples   : adc12_bank(0 to CHANNELS - 1) := (others => (others => '0'));
  signal corrected : adc12_bank(0 to CHANNELS - 1);
  signal die_temp  : real := 0.0;
  signal stale_in  : boolean;
  signal updates   : natural;
begin
  clk <= not clk after 5 ns;

  dut : entity work.afe
    generic map (CHANNELS => CHANNELS, BITS => 12, FULL_SCALE => FULL_SCALE)
    port map (clk, enable, mode_bits, samples, corrected, die_temp, stale_in, updates);

  stimulus : process is
    alias raw is samples;
    constant CAL : calibration_table := default_calibration(CHANNELS);
  begin
    enable    <= '1';
    mode_bits <= "100";
    for ch in raw'range loop
      raw(ch) <= to_code(ch * 100 mV + 250 mV, FULL_SCALE, 12);
    end loop;
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    assert corrected(0) = to_signed(
      integer(real(to_integer(to_code(250 mV, FULL_SCALE, 12) - CAL(0).offset)) * real(CAL(0).scale)), 12)
      report "single-ended correction" severity error;

    mode_bits <= "110";
    raw(0)    <= to_code(550 mV, FULL_SCALE, 12);
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    assert abs (die_temp - 50.0) < 1.0
      report "die temperature " & real'image(die_temp) severity error;

    mode_bits <= "011";
    wait until rising_edge(clk);
    wait until rising_edge(clk);
    assert corrected = (corrected'range => (11 downto 0 => '0')) report "disabled channels" severity error;

    wait for 300 ns;
    assert stale_in report "input should be stale" severity error;
    assert updates = 2 report "updates " & integer'image(updates) severity error;
    std.env.finish;
  end process stimulus;
end architecture sim;
