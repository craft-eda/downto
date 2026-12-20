library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.sensor_pkg.all;

entity sensor_tb is
  generic (CHANNELS : positive := 4);
end entity sensor_tb;

architecture sim of sensor_tb is
  constant PERIOD : time := 10 ns;
  constant VREF   : voltage := 2_500 mV;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal samples : adc_array(0 to CHANNELS - 1) := (others => (others => '0'));
  signal strobe  : std_ulogic := '0';
  signal hottest : natural range 0 to CHANNELS - 1;
  signal peak    : real;
  signal alarm   : alarm_bus(0 to 1);
  signal done    : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity work.sensor_frontend
    generic map (CHANNELS => CHANNELS, VREF => VREF)
    port map (clk => clk, rst => rst, samples => samples, strobe => strobe,
              hottest => hottest, peak => peak, alarm => alarm);

  stimulus : process is
    file log : sample_file;
    variable status : file_open_status;
    variable value  : integer;
    variable count  : natural := 0;

    procedure apply(millivolts : integer_vector) is
    begin
      for i in 0 to CHANNELS - 1 loop
        samples(i) <= std_ulogic_vector(to_unsigned(to_code(millivolts(i) * 1 mV, VREF), adc_word'length));
        write(log, to_code(millivolts(i) * 1 mV, VREF));
      end loop;
      strobe <= '1';
      wait until rising_edge(clk);
      strobe <= '0';
      wait until rising_edge(clk);
      wait until rising_edge(clk);
    end procedure;
  begin
    file_open(status, log, "sensor_samples.bin", write_mode);
    assert status = open_ok report "cannot create sample log" severity failure;
    wait for 3 * PERIOD;
    wait until rising_edge(clk);
    rst <= '0';

    apply((900, 900, 500, 400));
    assert alarm = "00" report "unexpected alarm" severity error;

    apply((1300, 900, 500, 400));
    assert alarm(0) = '1' report "over-temperature not flagged" severity error;
    assert hottest = 0 severity error;
    report "peak " & real'image(peak) & " C on channel " & integer'image(hottest);

    apply((900, 900, 500, 0));
    assert alarm = "01" report "stuck channel not flagged" severity error;
    file_close(log);

    file_open(status, log, "sensor_samples.bin", read_mode);
    while not endfile(log) loop
      read(log, value);
      count := count + 1;
    end loop;
    file_close(log);
    assert count = 3 * CHANNELS report "log holds " & integer'image(count) & " samples"
      severity error;

    done <= true;
    finish;
  end process stimulus;
end architecture sim;
