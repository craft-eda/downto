-- Word type with a user resolution function, and the register map of a
-- small control/status register bank.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package bus_pkg is
  subtype word_t is std_ulogic_vector(15 downto 0);
  type word_array_t is array (natural range <>) of word_t;

  -- Value of a word nobody drives.
  constant IDLE_WORD : word_t := x"0000";

  -- One read-bus line: the wired OR of every connected driver, '0' when
  -- no driver is connected.
  type ulogic_list_t is array (natural range <>) of std_ulogic;
  function wired_or (drivers : ulogic_list_t) return std_ulogic;
  subtype wor_bit is wired_or std_ulogic;

  type reg_kind_t is (rw, ro, w1c);

  type reg_desc_t is record
    kind  : reg_kind_t;
    reset : word_t;
    mask  : word_t;  -- writable bits
  end record reg_desc_t;

  type reg_map_t is array (natural range <>) of reg_desc_t;

  constant REG_MAP : reg_map_t := (
    0 => (rw, x"0000", x"FFFF"),                         -- control
    1 => (rw, x"00A5", x"00FF"),                         -- low byte only
    2 => (ro, x"C0DE", x"FFFF"),                         -- identification
    3 => (kind => rw, reset => x"1234", mask => x"F0F0"),
    4 => (kind => ro, mask => x"0000", reset => x"0102"), -- version
    5 => (rw, x"FFFF", x"FFFF"),
    6 => (w1c, x"0000", x"00FF"),                        -- interrupt status
    7 => (rw, x"8001", x"8001"));

  function descriptor (index : natural) return reg_desc_t;
  function apply_write (desc : reg_desc_t; old, data : word_t) return word_t;
end package bus_pkg;

package body bus_pkg is
  function wired_or (drivers : ulogic_list_t) return std_ulogic is
    variable r : std_ulogic := '0';
  begin
    for i in drivers'range loop
      r := r or drivers(i);
    end loop;
    return r;
  end function wired_or;

  function descriptor (index : natural) return reg_desc_t is
  begin
    return REG_MAP(index mod REG_MAP'length);
  end function descriptor;

  function apply_write (desc : reg_desc_t; old, data : word_t) return word_t is
  begin
    case desc.kind is
      when rw  => return (old and not desc.mask) or (data and desc.mask);
      when ro  => return old;
      when w1c => return old and not (data and desc.mask);
    end case;
  end function apply_write;
end package body bus_pkg;
