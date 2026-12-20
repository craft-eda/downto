library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package ram_words_pkg is
  subtype byte_t is std_ulogic_vector(7 downto 0);

  type descriptor_t is record
    base   : unsigned(15 downto 0);
    length : natural range 0 to 4095;
    kind   : character;
    valid  : boolean;
  end record;

  constant EMPTY_DESCRIPTOR : descriptor_t := (base => x"0000", length => 0, kind => '-', valid => false);

  function byte_pattern(address : natural) return byte_t;
  function zero_byte(address : natural) return byte_t;
  function descriptor_at(address : natural) return descriptor_t;
  function "="(l, r : descriptor_t) return boolean;
end package ram_words_pkg;

package body ram_words_pkg is
  function byte_pattern(address : natural) return byte_t is
  begin
    return std_ulogic_vector(to_unsigned((address * 7 + 3) mod 256, 8));
  end function;

  function zero_byte(address : natural) return byte_t is
  begin
    return (others => '0');
  end function;

  function descriptor_at(address : natural) return descriptor_t is
    constant KINDS : string := "rwx";
  begin
    if address mod 4 = 3 then
      return EMPTY_DESCRIPTOR;
    end if;
    return (base   => to_unsigned(address * 256, 16),
            length => 64 * (address mod 4 + 1),
            kind   => KINDS(KINDS'low + address mod 3),
            valid  => true);
  end function;

  -- Invalid descriptors compare equal regardless of their payload.
  function "="(l, r : descriptor_t) return boolean is
  begin
    if not l.valid and not r.valid then
      return true;
    end if;
    return l.valid = r.valid and l.base = r.base and l.length = r.length and l.kind = r.kind;
  end function;
end package body ram_words_pkg;
