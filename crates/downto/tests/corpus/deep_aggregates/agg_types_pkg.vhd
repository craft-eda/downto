-- Matrices, lane configurations and frame records for a small tile engine,
-- with constants written as nested named, positional, range and others
-- aggregates.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package agg_types_pkg is
  type matrix_t is array (natural range <>, natural range <>) of integer;
  subtype mat4_t is matrix_t(0 to 3, 0 to 3);

  constant IDENTITY : mat4_t := (
    0 => (0 => 1, others => 0),
    1 => (1 => 1, others => 0),
    2 => (2 => 1, others => 0),
    3 => (3 => 1, others => 0));

  constant ROTATE : mat4_t := ((0, 1, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1), (1, 0, 0, 0));

  constant HADAMARD : mat4_t := (
    (1, 1, 1, 1),
    (1, -1, 1, -1),
    (1, 1, -1, -1),
    (1, -1, -1, 1));

  constant SPARSE : mat4_t := (
    0 | 3  => (0 to 1 => 2, others => 0),
    1 to 2 => (others => -1));

  type matrix_list_t is array (natural range <>) of mat4_t;

  constant MATRICES : matrix_list_t := (IDENTITY, ROTATE, HADAMARD, SPARSE);

  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array_t is array (natural range <>) of byte_t;

  type lane_cfg_t is record
    enable : boolean;
    gain   : integer range -8 to 7;
    taps   : integer_vector(0 to 3);
    name   : string(1 to 4);
  end record lane_cfg_t;

  type lane_cfg_array_t is array (natural range <>) of lane_cfg_t;

  constant DEFAULT_LANES : lane_cfg_array_t(0 to 3) := (
    0      => (true, 1, (1, 2, 3, 4), "ln_0"),
    1 to 2 => (enable => true, gain => -2, taps => (0 => 5, others => 0), name => "mid "),
    others => (enable => false, gain => 0, taps => (others => 0), name => "off "));

  constant ALT_LANES : lane_cfg_array_t(0 to 3) := (
    3      => DEFAULT_LANES(0),
    0      => (name => "edge", taps => (1, -1, others => 0), gain => 3, enable => true),
    1 | 2  => (true, 1, (0 | 2 => 1, 1 | 3 => 0), "skip"));

  type vector4_t is array (0 to 3) of integer;
  type tile_t is array (0 to 3) of vector4_t;

  constant ZERO_TILE : tile_t := (others => (others => 0));

  type frame_t is record
    header  : byte_array_t(0 to 3);
    payload : byte_array_t(0 to 15);
    check   : std_ulogic_vector(15 downto 0);
  end record frame_t;

  constant EMPTY_FRAME : frame_t := (
    header  => (others => x"00"),
    payload => (others => (others => '0')),
    check   => (others => '0'));

  function multiply (m : mat4_t; t : tile_t) return tile_t;
  function apply_lane (cfg : lane_cfg_t; row : vector4_t) return vector4_t;
  function to_byte (v : integer) return byte_t;
  function checksum (bytes : byte_array_t) return std_ulogic_vector;
  function header_for (index, matrix : natural) return byte_array_t;
end package agg_types_pkg;

package body agg_types_pkg is
  function multiply (m : mat4_t; t : tile_t) return tile_t is
    variable r : tile_t := ZERO_TILE;
  begin
    for i in m'range(1) loop
      for j in vector4_t'range loop
        for k in m'range(2) loop
          r(i)(j) := r(i)(j) + m(i, k) * t(k)(j);
        end loop;
      end loop;
    end loop;
    return r;
  end function multiply;

  function apply_lane (cfg : lane_cfg_t; row : vector4_t) return vector4_t is
    variable r   : vector4_t := (others => 0);
    variable acc : integer;
  begin
    if not cfg.enable then
      return r;
    end if;
    for c in row'range loop
      acc := 0;
      for k in cfg.taps'range loop
        if c - k >= row'low then
          acc := acc + cfg.taps(k) * row(c - k);
        end if;
      end loop;
      r(c) := cfg.gain * acc;
    end loop;
    return r;
  end function apply_lane;

  function to_byte (v : integer) return byte_t is
    variable s : integer := v;
  begin
    if s > 127 then
      s := 127;
    elsif s < -128 then
      s := -128;
    end if;
    return std_ulogic_vector(to_signed(s, 8));
  end function to_byte;

  function checksum (bytes : byte_array_t) return std_ulogic_vector is
    variable s : natural := 0;
  begin
    for i in bytes'range loop
      s := (s + (i - bytes'low + 1) * to_integer(unsigned(bytes(i)))) mod 65536;
    end loop;
    -- Slices as choices: each half is a byte-wide vector.
    return std_ulogic_vector'(
      15 downto 8 => std_ulogic_vector(to_unsigned(s / 256, 8)),
      7 downto 0  => std_ulogic_vector(to_unsigned(s mod 256, 8)));
  end function checksum;

  function header_for (index, matrix : natural) return byte_array_t is
    constant H : byte_array_t(0 to 3) := (
      x"A5",
      std_ulogic_vector(to_unsigned(index mod 256, 8)),
      std_ulogic_vector(to_unsigned(matrix, 8)),
      x"5A");
  begin
    return H;
  end function header_for;
end package body agg_types_pkg;
