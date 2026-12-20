library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package adc_pkg is
  type voltage is range -10_000_000 to 10_000_000
    units
      uV;
      mV = 1000 uV;
      V  = 1000 mV;
    end units;

  type celsius is range -273.15 to 1_000.0;
  subtype ambient is celsius range -40.0 to 125.0;

  constant SENSOR_OFFSET : voltage;
  constant SENSOR_SLOPE  : voltage;

  type channel_rec is record
    name : string;
    raw  : unsigned;
    peak : unsigned;
  end record;
  type channel_array is array (natural range <>) of channel_rec;

  type code_file is file of integer;
  type temp_file is file of celsius;

  function to_voltage(code : unsigned; vref : voltage) return voltage;
  function to_celsius(level : voltage) return celsius;
  function from_celsius(t : celsius; vref : voltage; bits : positive) return natural;
  function channel_name(index : natural) return string;
end package adc_pkg;

package body adc_pkg is
  constant SENSOR_OFFSET : voltage := 500 mV;
  constant SENSOR_SLOPE  : voltage := 10 mV;

  function to_voltage(code : unsigned; vref : voltage) return voltage is
    constant full_scale : natural := 2 ** code'length;
  begin
    return integer(real(vref / uV) * real(to_integer(code)) / real(full_scale)) * 1 uV;
  end function;

  function to_celsius(level : voltage) return celsius is
  begin
    return celsius(real((level - SENSOR_OFFSET) / uV) / real(SENSOR_SLOPE / uV));
  end function;

  function from_celsius(t : celsius; vref : voltage; bits : positive) return natural is
    constant level : real := real(SENSOR_OFFSET / uV) + real(t) * real(SENSOR_SLOPE / uV);
  begin
    return natural(level * 2.0 ** bits / real(vref / uV));
  end function;

  function channel_name(index : natural) return string is
    constant digits : string(1 to 2) := (character'val(character'pos('0') + index / 10),
                                         character'val(character'pos('0') + index mod 10));
  begin
    return "adc_ch" & digits;
  end function;
end package body adc_pkg;
