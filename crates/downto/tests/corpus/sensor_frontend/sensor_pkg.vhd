library ieee;
use ieee.std_logic_1164.all;

package sensor_pkg is
  constant ADC_BITS : positive := 12;

  type voltage is range -2_000_000_000 to 2_000_000_000
    units
      uV;
      mV = 1000 uV;
      V = 1000 mV;
    end units;

  type celsius is range -273.15 to 1_000.0;
  subtype board_temp is celsius range -40.0 to 125.0;

  type sample_array is array (natural range <>) of std_ulogic_vector;
  subtype adc_word is std_ulogic_vector(ADC_BITS - 1 downto 0);
  subtype adc_array is sample_array(open)(adc_word'range);

  type channel_cfg_t is record
    name      : string;
    gain      : real;
    offset    : voltage;
    limit     : board_temp;
  end record;
  subtype short_cfg_t is channel_cfg_t(name(1 to 4));
  type cfg_array is array (natural range <>) of short_cfg_t;

  function any_high(drivers : std_ulogic_vector) return std_ulogic;
  subtype alarm_bus is (any_high) std_ulogic_vector;

  type sample_file is file of integer;

  constant DEFAULT_CFG : cfg_array := (
    (name => "VCOR", gain => 0.0125, offset => 500 mV, limit => 85.0),
    (name => "VDDR", gain => 0.0125, offset => 500 mV, limit => 95.0),
    (name => "PHY0", gain => 0.0250, offset => 250 mV, limit => 105.0),
    (name => "AMB0", gain => 0.0050, offset => 0 mV, limit => 60.0)
  );

  function lsb(vref : voltage) return voltage;
  function to_code(level : voltage; vref : voltage) return natural;
  function to_temp(code : natural; cfg : short_cfg_t; vref : voltage) return celsius;
  function limit_code(cfg : short_cfg_t; vref : voltage) return natural;
end package sensor_pkg;

package body sensor_pkg is
  function any_high(drivers : std_ulogic_vector) return std_ulogic is
    variable result : std_ulogic := '0';
  begin
    for i in drivers'range loop
      if drivers(i) = '1' or drivers(i) = 'H' then
        result := '1';
      elsif is_x(drivers(i)) and result = '0' then
        result := 'X';
      end if;
    end loop;
    return result;
  end function;

  function lsb(vref : voltage) return voltage is
  begin
    return vref / 2 ** ADC_BITS;
  end function;

  function to_code(level : voltage; vref : voltage) return natural is
  begin
    if level <= 0 uV then
      return 0;
    elsif level >= vref then
      return 2 ** ADC_BITS - 1;
    end if;
    return level / lsb(vref);
  end function;

  function to_temp(code : natural; cfg : short_cfg_t; vref : voltage) return celsius is
    constant FULL_SCALE : real := 2.0 ** ADC_BITS;
    constant MILLIVOLTS : real := real(vref / 1 mV) * real(code) / FULL_SCALE;
  begin
    return celsius((MILLIVOLTS - real(cfg.offset / 1 mV)) * cfg.gain * 10.0);
  end function;

  function limit_code(cfg : short_cfg_t; vref : voltage) return natural is
    constant MILLIVOLTS : real := real(cfg.limit) / (cfg.gain * 10.0) + real(cfg.offset / 1 mV);
  begin
    return to_code(integer(MILLIVOLTS) * 1 mV, vref);
  end function;
end package body sensor_pkg;
