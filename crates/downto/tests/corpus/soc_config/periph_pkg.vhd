library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package periph_pkg is
  subtype word_t is std_ulogic_vector(31 downto 0);
  type word_vector is array (natural range <>) of word_t;

  type slot_kind is (SLOT_EMPTY, SLOT_GPIO, SLOT_TIMER);
  type slot_layout is array (natural range <>) of slot_kind;

  constant DEFAULT_LAYOUT : slot_layout := (SLOT_GPIO, SLOT_TIMER, SLOT_EMPTY, SLOT_GPIO);

  function count(layout : slot_layout; kind : slot_kind) return natural;
  function slot_bits(slots : positive) return natural;
  function select_slot(addr : std_ulogic_vector; slots : positive) return natural;
end package periph_pkg;

package body periph_pkg is
  function count(layout : slot_layout; kind : slot_kind) return natural is
    variable n : natural := 0;
  begin
    for i in layout'range loop
      if layout(i) = kind then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function;

  function slot_bits(slots : positive) return natural is
    variable bits : natural := 0;
  begin
    while 2 ** bits < slots loop
      bits := bits + 1;
    end loop;
    return bits;
  end function;

  function select_slot(addr : std_ulogic_vector; slots : positive) return natural is
    constant BITS : natural := slot_bits(slots);
    alias a : std_ulogic_vector(addr'length - 1 downto 0) is addr;
  begin
    if BITS = 0 then
      return 0;
    end if;
    return to_integer(unsigned(a(a'high downto a'high - BITS + 1)));
  end function;
end package body periph_pkg;
