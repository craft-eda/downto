library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.sensor_pkg.all;

entity sensor_frontend is
  generic (
    CHANNELS   : positive := 4;
    VREF       : voltage := voltage'value("2500 mV");
    CONFIG     : cfg_array := DEFAULT_CFG;
    HYSTERESIS : natural := 8
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    samples : in  adc_array(0 to CHANNELS - 1);
    strobe  : in  std_ulogic;
    hottest : out natural range 0 to CHANNELS - 1;
    peak    : out real;
    alarm   : out alarm_bus(0 to 1)
  );
end entity sensor_frontend;

architecture rtl of sensor_frontend is
  type code_array is array (natural range <>) of natural;
  type temp_array is array (natural range <>) of celsius;

  function limits return code_array is
    variable result : code_array(0 to CHANNELS - 1);
  begin
    for i in result'range loop
      result(i) := limit_code(CONFIG(CONFIG'low + i), VREF);
    end loop;
    return result;
  end function;

  constant LIMIT_CODES : code_array(0 to CHANNELS - 1) := limits;
  constant RESOLUTION  : voltage := lsb(VREF);

  signal temps : temp_array(0 to CHANNELS - 1) := (others => 0.0);
  signal latched : adc_array(0 to CHANNELS - 1);
begin
  assert CONFIG'length >= CHANNELS report "missing channel configuration" severity failure;
  assert RESOLUTION > 0 uV report "VREF too small for " & integer'image(ADC_BITS) & " bits"
    severity failure;
  assert adc_word'length = ADC_BITS and latched'element'length = ADC_BITS severity failure;

  capture : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        latched <= (others => (others => '0'));
      elsif strobe = '1' then
        latched <= samples;
      end if;
    end if;
  end process capture;

  channel : for i in 0 to CHANNELS - 1 generate
    constant CFG : short_cfg_t := CONFIG(CONFIG'low + i);
    signal over  : std_ulogic := '0';
    signal stuck : std_ulogic;
  begin
    convert : process (latched(i)) is
    begin
      temps(i) <= to_temp(to_integer(unsigned(latched(i))), CFG, VREF);
    end process convert;

    hysteresis_check : process (clk) is
      variable code : natural;
    begin
      if rising_edge(clk) then
        code := to_integer(unsigned(latched(i)));
        if code > LIMIT_CODES(i) then
          over <= '1';
        elsif code + HYSTERESIS < LIMIT_CODES(i) then
          over <= '0';
        end if;
      end if;
    end process hysteresis_check;

    stuck <= '1' when unsigned(latched(i)) = 0 and rst = '0' else '0';
    alarm <= (0 => over, 1 => stuck);
  end generate channel;

  rank : process (temps) is
    variable best : natural range 0 to CHANNELS - 1;
  begin
    best := 0;
    for i in 1 to CHANNELS - 1 loop
      if temps(i) > temps(best) then
        best := i;
      end if;
    end loop;
    hottest <= best;
    peak    <= real(temps(best));
  end process rank;
end architecture rtl;
