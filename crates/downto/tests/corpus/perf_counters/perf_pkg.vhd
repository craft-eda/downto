library ieee;
use ieee.std_logic_1164.all;

package perf_pkg is
  constant BYTE_BITS : positive := 8;
  type byte_lane_array is array (natural range <>) of std_ulogic_vector;
  subtype header_bytes is byte_lane_array(open)(BYTE_BITS - 1 downto 0);
  subtype header_byte is header_bytes'element;

  type limiter_kind_t is (UNLIMITED, BUCKET);

  type counter_id_t is (FRAMES_IN, FRAMES_DROPPED, STALL_CYCLES, BYTES_IN);
  type counter_array is array (counter_id_t) of natural;

  type stats_t is protected
    procedure add(id : counter_id_t; amount : natural := 1);
    impure function get(id : counter_id_t) return natural;
    impure function snapshot return counter_array;
    procedure reset;
  end protected stats_t;

  function ratio_percent(part, whole : natural) return natural;
end package perf_pkg;

package body perf_pkg is
  type stats_t is protected body
    variable counts : counter_array := (others => 0);

    procedure add(id : counter_id_t; amount : natural := 1) is
    begin
      counts(id) := counts(id) + amount;
    end procedure;

    impure function get(id : counter_id_t) return natural is
    begin
      return counts(id);
    end function;

    impure function snapshot return counter_array is
    begin
      return counts;
    end function;

    procedure reset is
    begin
      counts := (others => 0);
    end procedure;
  end protected body stats_t;

  function ratio_percent(part, whole : natural) return natural is
  begin
    if whole = 0 then
      return 0;
    end if;
    return part * 100 / whole;
  end function;
end package body perf_pkg;
