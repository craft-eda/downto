-- Subprograms with every class of formal parameter, defaults, and record
-- and array formals that callers associate element by element.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;

package assoc_pkg is
  subtype byte_t is unsigned(7 downto 0);
  type byte_array is array (natural range <>) of byte_t;

  type span_t is record
    lo : integer;
    hi : integer;
  end record span_t;

  type stats_t is record
    total : integer;
    count : natural;
    peak  : integer;
  end record stats_t;

  constant NO_STATS : stats_t := (total => 0, count => 0, peak => integer'low);

  -- Signal parameters.
  procedure pulse (
    signal s     : out std_ulogic;
    constant len : in time := 10 ns;
    level        : in std_ulogic := '1');
  procedure wait_cycles (signal clk : in std_ulogic; n : in natural := 1);
  procedure toggle (signal s : inout std_ulogic);
  procedure drive_bytes (signal b : out byte_array; constant values : in byte_array);

  -- Variable parameters.
  procedure accumulate (
    variable stats : inout stats_t;
    constant x     : in integer;
    constant weight : in integer := 1);
  procedure split (constant word : in unsigned(15 downto 0); variable hi, lo : out byte_t);

  -- File parameters.
  procedure log_line (file f : text; msg : in string; indent : in natural := 0);

  -- Constant parameters with defaults; a record formal.
  function checksum (
    data   : byte_array;
    seed   : natural := 0;
    invert : boolean := false) return natural;
  function width_of (s : span_t) return natural;
  function clip (x : integer; s : span_t := (lo => 0, hi => 255)) return integer;

  -- Conversions usable in port maps.
  function to_int (u : unsigned) return integer;
  function to_byte (i : integer) return byte_t;
  function to_slv (u : unsigned) return std_ulogic_vector;
end package assoc_pkg;

package body assoc_pkg is
  procedure pulse (
    signal s     : out std_ulogic;
    constant len : in time := 10 ns;
    level        : in std_ulogic := '1') is
  begin
    s <= level;
    wait for len;
    s <= not level;
  end procedure pulse;

  procedure wait_cycles (signal clk : in std_ulogic; n : in natural := 1) is
  begin
    for i in 1 to n loop
      wait until rising_edge(clk);
    end loop;
  end procedure wait_cycles;

  procedure toggle (signal s : inout std_ulogic) is
  begin
    s <= not s;
  end procedure toggle;

  procedure drive_bytes (signal b : out byte_array; constant values : in byte_array) is
  begin
    assert b'length = values'length severity failure;
    b <= values;
  end procedure drive_bytes;

  procedure accumulate (
    variable stats : inout stats_t;
    constant x     : in integer;
    constant weight : in integer := 1) is
  begin
    stats.total := stats.total + x * weight;
    stats.count := stats.count + 1;
    if x > stats.peak then
      stats.peak := x;
    end if;
  end procedure accumulate;

  procedure split (constant word : in unsigned(15 downto 0); variable hi, lo : out byte_t) is
  begin
    hi := word(15 downto 8);
    lo := word(7 downto 0);
  end procedure split;

  procedure log_line (file f : text; msg : in string; indent : in natural := 0) is
    variable l : line;
  begin
    write(l, string'(1 to 2 * indent => ' '));
    write(l, msg);
    writeline(f, l);
  end procedure log_line;

  function checksum (
    data   : byte_array;
    seed   : natural := 0;
    invert : boolean := false) return natural is
    variable sum : natural := seed;
  begin
    for i in data'range loop
      sum := (sum + to_integer(data(i))) mod 65536;
    end loop;
    if invert then
      return 65535 - sum;
    end if;
    return sum;
  end function checksum;

  function width_of (s : span_t) return natural is
  begin
    return s.hi - s.lo + 1;
  end function width_of;

  function clip (x : integer; s : span_t := (lo => 0, hi => 255)) return integer is
  begin
    if x < s.lo then
      return s.lo;
    elsif x > s.hi then
      return s.hi;
    end if;
    return x;
  end function clip;

  function to_int (u : unsigned) return integer is
  begin
    return to_integer(u);
  end function to_int;

  function to_byte (i : integer) return byte_t is
  begin
    return to_unsigned(i mod 256, 8);
  end function to_byte;

  function to_slv (u : unsigned) return std_ulogic_vector is
  begin
    return std_ulogic_vector(u);
  end function to_slv;
end package body assoc_pkg;
