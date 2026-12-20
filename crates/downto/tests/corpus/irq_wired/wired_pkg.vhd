library ieee;
use ieee.std_logic_1164.all;

package wired_pkg is
  -- Open-drain style OR: any asserted driver wins, released drivers are 'Z'.
  function wired_or(drivers : std_ulogic_vector) return std_ulogic;
  function wired_and(drivers : bit_vector) return bit;
  function highest(owners : integer_vector) return integer;
  -- Board-level pull-down on released lines.
  function pulled_down(lines : std_ulogic_vector) return std_ulogic_vector;

  subtype irq_line   is wired_or std_ulogic;
  subtype irq_vector is (wired_or) std_ulogic_vector;
  subtype wand_bit   is wired_and bit;
  subtype owner_id   is highest integer;

  constant NO_OWNER : integer := -1;
end package wired_pkg;

package body wired_pkg is
  function wired_or(drivers : std_ulogic_vector) return std_ulogic is
    variable result : std_ulogic := 'Z';
  begin
    for i in drivers'range loop
      case drivers(i) is
        when '1' | 'H'       => return '1';
        when '0' | 'L'       => result := '0';
        when 'U' | 'X' | 'W' => if result = 'Z' then result := 'X'; end if;
        when others          => null;
      end case;
    end loop;
    return result;
  end function;

  function wired_and(drivers : bit_vector) return bit is
  begin
    for i in drivers'range loop
      if drivers(i) = '0' then
        return '0';
      end if;
    end loop;
    return '1';
  end function;

  function highest(owners : integer_vector) return integer is
    variable result : integer := NO_OWNER;
  begin
    for i in owners'range loop
      if owners(i) > result then
        result := owners(i);
      end if;
    end loop;
    return result;
  end function;

  function pulled_down(lines : std_ulogic_vector) return std_ulogic_vector is
    variable result : std_ulogic_vector(lines'range);
  begin
    for i in lines'range loop
      if lines(i) = 'Z' then
        result(i) := '0';
      else
        result(i) := To_X01(lines(i));
      end if;
    end loop;
    return result;
  end function;
end package body wired_pkg;
