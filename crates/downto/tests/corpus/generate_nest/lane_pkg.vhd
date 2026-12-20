-- Lane kinds and reference functions for the configurable lane array.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package lane_pkg is
  type lane_kind_t is (pass, invert, reverse, popcount, parity, swap_halves);

  type kind_vector_t is array (natural range <>) of lane_kind_t;
  type word_array_t is array (natural range <>) of std_ulogic_vector;

  function ceil_log2 (n : positive) return natural;
  function default_kinds (lanes : positive) return kind_vector_t;
  function lane_reference (kind : lane_kind_t; word : std_ulogic_vector) return std_ulogic_vector;
end package lane_pkg;

package body lane_pkg is
  function ceil_log2 (n : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < n loop
      bits := bits + 1;
    end loop;
    return bits;
  end function ceil_log2;

  function default_kinds (lanes : positive) return kind_vector_t is
    variable kinds : kind_vector_t(0 to lanes - 1);
    constant COUNT : positive := lane_kind_t'pos(lane_kind_t'high) + 1;
  begin
    for i in kinds'range loop
      kinds(i) := lane_kind_t'val(i mod COUNT);
    end loop;
    return kinds;
  end function default_kinds;

  function lane_reference (kind : lane_kind_t; word : std_ulogic_vector) return std_ulogic_vector is
    alias w      : std_ulogic_vector(word'length - 1 downto 0) is word;
    variable r   : std_ulogic_vector(w'range) := (others => '0');
    variable n   : natural := 0;
    constant H   : natural := w'length / 2;
  begin
    case kind is
      when pass =>
        r := w;
      when invert =>
        r := not w;
      when reverse =>
        for i in w'range loop
          r(i) := w(w'high - i);
        end loop;
      when popcount =>
        for i in w'range loop
          if w(i) = '1' then
            n := n + 1;
          end if;
        end loop;
        r := std_ulogic_vector(to_unsigned(n, r'length));
      when parity =>
        r(0) := xor w;
      when swap_halves =>
        if H = 0 then
          r := w;
        else
          r := w(H - 1 downto 0) & w(w'high downto H);
        end if;
    end case;
    return r;
  end function lane_reference;
end package body lane_pkg;
