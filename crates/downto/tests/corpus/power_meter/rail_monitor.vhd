library ieee;
use ieee.std_logic_1164.all;
use work.power_units_pkg.all;

entity rail_monitor is
  generic (
    SAMPLE_PERIOD : time    := 1 us;
    ADC_LATENCY   : time    := 120 ns;
    LIMIT         : power   := 2 W;
    OVERTEMP      : celsius := 105.0
  );
  port (
    clk       : in  std_ulogic;
    sel_gain  : in  std_ulogic_vector(1 downto 0);
    rail_v    : in  rail_volts_t;
    rail_amps : in  real_vector(0 to 3);
    die_temp  : in  celsius;
    rail      : buffer rail_t := CORE;
    reading   : out power;
    alarm     : out std_ulogic
  );
begin
  assert SAMPLE_PERIOD > 4 * ADC_LATENCY
    report rail_monitor'path_name & ": sample period too short for the ADC"
    severity failure;

  sample_spacing : postponed process (rail) is
    variable last : time := 0 ns;
  begin
    if rail'event and last > 0 ns then
      assert now - last >= SAMPLE_PERIOD - ADC_LATENCY
        report "rail switched after " & time'image(now - last) severity warning;
    end if;
    last := now;
  end process sample_spacing;
end entity rail_monitor;

architecture behavioural of rail_monitor is
  signal tick       : std_ulogic := '0';
  signal raw        : power := 0 uW;
  signal converted  : power := 0 uW;
  signal gain_shift : natural range 0 to 3;
  signal settled    : boolean;
begin
  tick <= not tick after SAMPLE_PERIOD / 2;

  with sel_gain select?
    gain_shift <= 0 when "0-",
                  2 when "10",
                  3 when "11",
                  0 when others;

  -- The ADC output lags the multiplexer; glitches shorter than a twelfth of it are lost.
  raw <= reject ADC_LATENCY / 12 inertial
         to_power(rail_v(rail), rail_amps(rail_t'pos(rail))) after ADC_LATENCY;
  converted <= transport derate(raw, die_temp) after 5 ns;
  settled <= rail'stable(ADC_LATENCY);

  scan : process (tick) is
  begin
    if tick'event and tick'last_value = '1' and now = 0 ns then
      report scan'instance_name & " starts on " & rail_t'image(rail);
    end if;
    if rising_edge(tick) then
      rail <= next_rail(rail);
    end if;
  end process scan;

  report_proc : process (clk) is
  begin
    if rising_edge(clk) then
      if settled and converted'quiet(2 ns) then
        reading <= converted / 2 ** gain_shift;
        if reading'driving and reading'driving_value > LIMIT then
          alarm <= '1';
        elsif die_temp > OVERTEMP then
          alarm <= '1';
        else
          alarm <= '0';
        end if;
      end if;
    end if;
  end process report_proc;

  trace : postponed process (converted'transaction) is
  begin
    if converted'active or converted'last_active < 1 ns then
      null;
    end if;
    assert converted'delayed(1 ns) <= power'high report "conversion overflow" severity failure;
  end process trace;
end architecture behavioural;
