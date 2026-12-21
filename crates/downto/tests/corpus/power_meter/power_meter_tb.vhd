library ieee;
use ieee.std_logic_1164.all;
use std.textio.all;
use work.power_units_pkg.all;

entity power_meter_tb is
  generic (
    AMBIENT  : string := "45.5";
    LIMIT_MW : natural := 1500
  );
end entity power_meter_tb;

architecture sim of power_meter_tb is
  constant START_TEMP : celsius := celsius'value(AMBIENT);
  constant LIMIT      : power := LIMIT_MW * mW;

  shared variable meter : energy_meter;

  signal clk      : std_ulogic := '0';
  signal sel_gain : std_ulogic_vector(1 downto 0) := "01";
  signal rail_v   : rail_volts_t := NOMINAL;
  signal amps     : real_vector(0 to 3) := (0.35, 0.05, 0.01, 0.12);
  signal temp     : celsius := START_TEMP;
  signal rail     : rail_t;
  signal reading  : power;
  signal alarm    : std_ulogic;
  signal running  : boolean := true;
  -- Per rail, the readings that matched the expected power; any mismatch.
  signal matched  : integer_vector(0 to 3) := (others => 0);
  signal mismatch : boolean := false;
  signal tripped  : boolean := false;
begin
  assert power'image(LIMIT) = integer'image(LIMIT_MW * 1000) & " uw"
    report "unexpected physical image " & power'image(LIMIT) severity failure;
  assert rail_t'leftof(IO) = CORE and rail_t'rightof(ANALOG) = MEMORY;
  assert efficiency(1 W, 2 W) = 0.5;

  clk <= not clk after 10 ns when running;

  dut : entity work.rail_monitor
    generic map (SAMPLE_PERIOD => 400 ns, ADC_LATENCY => 60 ns, LIMIT => LIMIT)
    port map (clk, sel_gain, rail_v, amps, temp, rail, reading, alarm);

  integrate : process (clk) is
  begin
    if rising_edge(clk) then
      meter.add(rail, reading, 20 ns);
    end if;
  end process integrate;

  -- Rail power is volts times amps: 0.9 V * 0.35 A = 315 mW, 3.3 V * 0.05 A =
  -- 165 mW, 1.8 V * 0.01 A = 18 mW and 1.2 V * 0.12 A = 144 mW, raised by
  -- 0.4 % per degree above 85 degrees. Readings are checked once a rail has
  -- been selected for 100 ns, while the temperature is the ambient one.
  monitor : process (clk) is
    constant MILLIWATTS : real_vector(0 to 3) := (315.0, 165.0, 18.0, 144.0);
    variable derating : real := 1.0;
    variable expected : real;
    variable i : natural;
  begin
    if START_TEMP > 85.0 then
      derating := 1.0 + 0.004 * real(START_TEMP - 85.0);
    end if;
    if rising_edge(clk) and temp = START_TEMP then
      if alarm = '1' then
        tripped <= true;
      end if;
      if rail'stable(100 ns) and now >= 100 ns then
        i := rail_t'pos(rail);
        expected := MILLIWATTS(i) * 1000.0 * derating;
        if abs (real(reading / uW) - expected) <= 1.0 then
          matched(i) <= matched(i) + 1;
        else
          mismatch <= true;
        end if;
        assert abs (real(reading / uW) - expected) <= 1.0
          report rail_t'image(rail) & " reads " & power'image(reading) & ", expected "
               & real'image(expected) & " uW" severity error;
      end if;
    end if;
  end process monitor;

  stimulus : process is
    file samples : sample_file;
    file log     : text_log;
    variable s   : sample_t;
    variable n   : natural := 0;
    variable status : file_open_status;
  begin
    file_open(status, samples, "power_meter_samples.bin", write_mode);
    assert status = open_ok report "cannot create sample file" severity failure;
    for i in 1 to 16 loop
      wait for 400 ns;
      write(samples, (rail, rail_v(rail), amps(rail_t'pos(rail)), temp));
    end loop;
    file_close(samples);

    temp <= 110.0;
    wait for 2 us;
    assert alarm = '1' report "over-temperature not flagged" severity error;

    file_open(samples, "power_meter_samples.bin", read_mode);
    while not endfile(samples) loop
      read(samples, s);
      n := n + 1;
      assert s.volts = NOMINAL(s.rail) report "sample corrupted" severity failure;
    end loop;
    file_close(samples);
    assert n = 16;

    file_open(log, "power_meter_log.txt", write_mode);
    write(log, "hottest rail " & rail_t'image(meter.hottest));
    file_close(log);
    assert meter.hottest = CORE report "core rail should dominate" severity error;

    -- Only the core rail can exceed a limit, and only one below 315 mW.
    assert tripped = (LIMIT < 315 mW)
      report "alarm before over-temperature: " & boolean'image(tripped) severity error;
    for r in matched'range loop
      assert matched(r) > 0
        report rail_t'image(rail_t'val(r)) & " never checked" severity error;
    end loop;
    if not mismatch and tripped = (LIMIT < 315 mW) and matched(1) > 0
       and matched(0) > 0 and matched(2) > 0 and matched(3) > 0
       and meter.hottest = CORE and alarm = '1' and n = 16 then
      report "power_meter: PASS";
    end if;
    running <= false;
    std.env.finish;
  end process stimulus;
end architecture sim;
