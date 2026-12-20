-- Entries of the insertion sorter. The key and identifier widths are left
-- open in the record type and fixed by record constraints where used.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package sorter_pkg is
  type entry_t is record
    valid : std_ulogic;
    key   : unsigned;
    id    : unsigned;
  end record entry_t;

  type entry_array is array (natural range <>) of entry_t;

  -- Whether `a` must stay ahead of `b`: valid entries come first, by key;
  -- equal keys keep their arrival order, so a new entry goes after them.
  function goes_before (new_key : unsigned; held : entry_t) return boolean;

  function empty_entry (key_bits, id_bits : positive) return entry_t;
end package sorter_pkg;

package body sorter_pkg is
  function goes_before (new_key : unsigned; held : entry_t) return boolean is
  begin
    return held.valid = '0' or new_key < held.key;
  end function goes_before;

  function empty_entry (key_bits, id_bits : positive) return entry_t is
    variable e : entry_t(key(key_bits - 1 downto 0), id(id_bits - 1 downto 0));
  begin
    e.valid := '0';
    e.key   := (others => '0');
    e.id    := (others => '0');
    return e;
  end function empty_entry;
end package body sorter_pkg;
