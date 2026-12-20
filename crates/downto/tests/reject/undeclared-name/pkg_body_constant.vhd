library ieee;
use ieee.std_logic_1164.all;

package word_pack is
  constant WORD_WIDTH : positive := 32;
  constant BYTES      : positive := WORD_WIDTH / 8;
  subtype word_t is std_ulogic_vector(WORD_WIDTH - 1 downto 0);
  subtype byte_t is std_ulogic_vector(7 downto 0);
  type byte_array is array (natural range <>) of byte_t;

  function split(w : word_t) return byte_array;
  function join(b : byte_array) return word_t;
end package word_pack;

package body word_pack is
  function split(w : word_t) return byte_array is
    variable result : byte_array(0 to BYTES - 1);
  begin
    for i in result'range loop
      result(i) := w(8 * i + 7 downto 8 * i);
    end loop;
    return result;
  end function;

  function join(b : byte_array) return word_t is
    variable result : std_ulogic_vector(WORD_BITS - 1 downto 0);
  begin
    for i in 0 to BYTES - 1 loop
      result(8 * i + 7 downto 8 * i) := b(b'low + i);
    end loop;
    return result;
  end function;
end package body word_pack;
