library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package afe_pkg is
  type voltage is range -2_000_000_000 to 2_000_000_000
    units
      uV;
      mV = 1000 uV;
      V  = 1000 mV;
    end units voltage;

  type gain is range 0.0 to 64.0;
  type celsius is range -273.15 to 1000.0;
  subtype rated_temp is celsius range -40.0 to 125.0;

  type sample_array is array (natural range <>) of signed;
  subtype adc12_bank is sample_array(open)(11 downto 0);

  type calibration is record
    offset : signed;
    scale  : gain;
    name   : string;
  end record calibration;
  subtype calibration12 is calibration(offset(11 downto 0), name(1 to 4));
  type calibration_table is array (natural range <>) of calibration12;

  type channel_mode is (OFF, SINGLE_ENDED, DIFFERENTIAL, THERMAL);

  function to_code(level : voltage; full_scale : voltage; bits : positive) return signed;
  function code_to_uv(code : signed; full_scale : voltage) return integer;
  function default_calibration(channels : positive) return calibration_table;
  function thermal(microvolts : integer) return celsius;
end package afe_pkg;

package body afe_pkg is
  function to_code(level : voltage; full_scale : voltage; bits : positive) return signed is
    constant FULL : real := 2.0 ** (bits - 1) - 1.0;
  begin
    return to_signed(integer(real(level / 1 uV) / real(full_scale / 1 uV) * FULL), bits);
  end function;

  function code_to_uv(code : signed; full_scale : voltage) return integer is
    constant FULL : real := 2.0 ** (code'length - 1) - 1.0;
  begin
    return integer(real(to_integer(code)) / FULL * real(full_scale / 1 uV));
  end function;

  function default_calibration(channels : positive) return calibration_table is
    variable table : calibration_table(0 to channels - 1);
  begin
    for ch in table'range loop
      table(ch) := (
        offset => to_signed(ch - channels / 2, 12),
        scale  => gain(1.0 + real(ch) * 0.125),
        name   => "ch" & character'val(character'pos('0') + ch mod 10) & "_");
    end loop;
    return table;
  end function;

  -- Linearised diode sensor: 600 mV at 25 C, -2 mV per degree.
  function thermal(microvolts : integer) return celsius is
  begin
    return celsius(25.0 + real(600_000 - microvolts) / 2_000.0);
  end function;
end package body afe_pkg;
