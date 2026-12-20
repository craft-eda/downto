context bus_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
end context bus_ctx;

context work.bus_ctx;

package bus_types is
  type target_kind_t is (RAM, ROM, \I/O\);
  type kind_list_t is array (natural range <>) of target_kind_t;

  type txn_t is record
    addr  : unsigned;
    data  : std_ulogic_vector;
    write : std_ulogic;
  end record;

  type word_array_t is array (natural range <>) of std_ulogic_vector;
  subtype lanes32_t is word_array_t(open)(31 downto 0);

  function any_high(v : std_ulogic_vector) return std_ulogic;
  subtype wired_or_bit is any_high std_ulogic;
  subtype wired_or_vector is (any_high) std_ulogic_vector;

  function decode_base(kinds : kind_list_t; index : natural) return unsigned;
  function count_kind(kinds : kind_list_t; k : target_kind_t) return natural;

  constant DEVICE_ID : std_ulogic_vector(15 downto 0) := 16x"BEE";
  constant IO_STRIDE : unsigned(15 downto 0) := 16d"4096";
end package bus_types;

package body bus_types is
  function any_high(v : std_ulogic_vector) return std_ulogic is
  begin
    for i in v'range loop
      if v(i) = '1' or v(i) = 'H' then
        return '1';
      end if;
    end loop;
    if v'length = 0 then
      return 'Z';
    end if;
    return '0';
  end function any_high;

  function decode_base(kinds : kind_list_t; index : natural) return unsigned is
    variable base : unsigned(15 downto 0) := x"0000";
  begin
    for i in 0 to index - 1 loop
      case kinds(i) is
        when RAM    => base := base + x"1000";
        when ROM    => base := base + x"0800";
        when \I/O\  => base := base + IO_STRIDE / 16;
      end case;
    end loop;
    return base;
  end function decode_base;

  function count_kind(kinds : kind_list_t; k : target_kind_t) return natural is
    variable n : natural := 0;
  begin
    for i in kinds'range loop
      if kinds(i) = k then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function;
end package body bus_types;
