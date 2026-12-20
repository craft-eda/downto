library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.adc_pkg.all;

entity adc_logger_tb is
  generic (CHANNELS : positive := 4; BITS : positive := 12);
end entity adc_logger_tb;

architecture sim of adc_logger_tb is
  constant VREF : voltage := 3 V + 300 mV;
  constant HOT  : celsius := 97.5;
  constant COLD : celsius := celsius'base'low + 300.0;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal valid   : std_ulogic := '0';
  signal channel : natural range 0 to CHANNELS - 1 := 0;
  signal code    : unsigned(BITS - 1 downto 0) := (others => '0');
  signal alarm   : std_ulogic_vector(CHANNELS - 1 downto 0);
  signal hottest : natural range 0 to CHANNELS - 1;
begin
  assert voltage'value("1 V") = 1000 mV severity failure;
  assert voltage'pos(voltage'rightof(0 uV)) = 1 severity failure;

  clk <= not clk after 5 ns;

  dut : entity work.adc_logger
    generic map (CHANNELS => CHANNELS, BITS => BITS, VREF_STR => "3300 mV", LIMIT => "85.0")
    port map (clk => clk, rst => rst, valid => valid, channel => channel, code => code,
              alarm => alarm, hottest => hottest);

  stimulus : process is
    file codes     : code_file;
    file readings  : temp_file;
    variable value : integer;
    variable temp  : celsius;
    variable count : natural := 0;
  begin
    file_open(codes, "adc_codes.bin", write_mode);
    for ch in 0 to CHANNELS - 1 loop
      write(codes, ch);
      write(codes, from_celsius(COLD + celsius(50.0 * real(ch) / real(CHANNELS)), VREF, BITS));
    end loop;
    write(codes, CHANNELS - 1);
    write(codes, from_celsius(HOT, VREF, BITS));
    file_close(codes);

    wait until rising_edge(clk);
    rst <= '0';
    file_open(codes, "adc_codes.bin", read_mode);
    file_open(readings, "adc_temps.bin", write_mode);
    while not endfile(codes) loop
      read(codes, value);
      channel <= value;
      read(codes, value);
      code  <= to_unsigned(value, BITS);
      valid <= '1';
      temp  := to_celsius(to_voltage(to_unsigned(value, BITS), VREF));
      write(readings, temp);
      count := count + 1;
      wait until rising_edge(clk);
    end loop;
    file_close(codes);
    file_close(readings);
    valid <= '0';
    wait until rising_edge(clk);
    wait for 1 ns;

    assert count = CHANNELS + 1 severity error;
    assert alarm(CHANNELS - 1) = '1' report "hot channel not flagged" severity error;
    assert alarm(0) = '0' report "cold channel flagged" severity error;
    assert hottest = CHANNELS - 1 severity error;

    file_open(readings, "adc_temps.bin", read_mode);
    for i in 1 to count loop
      read(readings, temp);
    end loop;
    assert abs (temp - HOT) < 0.5
      report "logged " & celsius'image(temp) severity error;
    file_close(readings);
    finish;
  end process stimulus;
end architecture sim;
