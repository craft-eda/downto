-- SDRAM commands, their pin encodings, timing parameters as physical
-- values and conversions from time to clock cycles.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package sdram_pkg is
  type frequency is range 0 to integer'high
    units
      Hz;
      kHz = 1000 Hz;
      MHz = 1000 kHz;
    end units frequency;

  type sdram_cmd_t is (cmd_nop, cmd_act, cmd_rd, cmd_wr, cmd_pre, cmd_ref, cmd_mrs);

  -- Active-low chip select, RAS, CAS and write enable.
  type pins_t is record
    cs_n, ras_n, cas_n, we_n : std_ulogic;
  end record pins_t;
  type pin_table_t is array (sdram_cmd_t) of pins_t;

  constant PIN_TABLE : pin_table_t := (
    cmd_nop => ('0', '1', '1', '1'),
    cmd_act => ('0', '0', '1', '1'),
    cmd_rd  => ('0', '1', '0', '1'),
    cmd_wr  => ('0', '1', '0', '0'),
    cmd_pre => ('0', '0', '1', '0'),
    cmd_ref => ('0', '0', '0', '1'),
    cmd_mrs => ('0', '0', '0', '0'));

  type sdram_timing_t is record
    t_rcd  : time;  -- activate to read or write
    t_rp   : time;  -- precharge to activate
    t_ras  : time;  -- activate to precharge
    t_wr   : time;  -- write recovery
    t_rfc  : time;  -- refresh cycle
    t_refi : time;  -- refresh interval
  end record sdram_timing_t;

  constant DEFAULT_TIMING : sdram_timing_t := (
    t_rcd => 20 ns, t_rp => 20 ns, t_ras => 42 ns, t_wr => 15 ns, t_rfc => 60 ns,
    t_refi => 1500 ns);

  constant BANKS     : positive := 4;
  constant CAS_CYCLES : positive := 2;
  subtype bank_t is natural range 0 to BANKS - 1;
  subtype data_t is std_ulogic_vector(15 downto 0);

  function period(f : frequency) return time;
  function cycles(t : time; clk_period : time) return natural;
  function decode(p : pins_t) return sdram_cmd_t;
  function image(f : frequency) return string;
end package sdram_pkg;

package body sdram_pkg is
  function period(f : frequency) return time is
  begin
    return 1 sec / (f / 1 Hz);
  end function period;

  function cycles(t : time; clk_period : time) return natural is
  begin
    -- Round up: a partial cycle still costs a whole one.
    return (t + clk_period - 1 fs) / clk_period;
  end function cycles;

  function decode(p : pins_t) return sdram_cmd_t is
  begin
    if p.cs_n /= '0' then
      return cmd_nop;
    end if;
    for c in sdram_cmd_t loop
      if PIN_TABLE(c) = p then
        return c;
      end if;
    end loop;
    return cmd_nop;
  end function decode;

  function image(f : frequency) return string is
  begin
    if f >= 1 MHz then
      return integer'image(f / 1 MHz) & " MHz";
    elsif f >= 1 kHz then
      return integer'image(f / 1 kHz) & " kHz";
    end if;
    return frequency'image(f);
  end function image;
end package body sdram_pkg;
