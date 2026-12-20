-- AXI4-Stream beat with sideband signals as one record whose vector
-- elements are constrained where the record is used.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package axis_pkg is
  type beat_t is record
    data : std_ulogic_vector;
    keep : std_ulogic_vector;
    last : std_ulogic;
    user : std_ulogic;  -- on the last beat: the packet is corrupt, drop it
  end record beat_t;

  function packed_width(data_width : positive) return positive;
  function pack(beat : beat_t) return std_ulogic_vector;
  function unpack(word : std_ulogic_vector; data_width : positive) return beat_t;
  function bytes_kept(keep : std_ulogic_vector) return natural;
  function log2_ceil(n : positive) return natural;
end package axis_pkg;

package body axis_pkg is
  function packed_width(data_width : positive) return positive is
  begin
    return data_width + data_width / 8 + 1;
  end function packed_width;

  -- The user bit is not stored: corrupt packets never reach the memory.
  function pack(beat : beat_t) return std_ulogic_vector is
  begin
    return beat.last & beat.keep & beat.data;
  end function pack;

  function unpack(word : std_ulogic_vector; data_width : positive) return beat_t is
    constant KEEP_W : positive := data_width / 8;
    alias w : std_ulogic_vector(word'length - 1 downto 0) is word;
    variable result : beat_t(data(data_width - 1 downto 0), keep(KEEP_W - 1 downto 0));
  begin
    result.data := w(data_width - 1 downto 0);
    result.keep := w(data_width + KEEP_W - 1 downto data_width);
    result.last := w(data_width + KEEP_W);
    result.user := '0';
    return result;
  end function unpack;

  function bytes_kept(keep : std_ulogic_vector) return natural is
    variable n : natural := 0;
  begin
    for i in keep'range loop
      next when keep(i) /= '1';
      n := n + 1;
    end loop;
    return n;
  end function bytes_kept;

  function log2_ceil(n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function log2_ceil;
end package body axis_pkg;
