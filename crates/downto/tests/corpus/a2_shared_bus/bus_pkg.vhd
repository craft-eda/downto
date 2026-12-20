library ieee;
use ieee.std_logic_1164.all;

package bus_pkg is
  function wired_or(drivers : std_ulogic_vector) return std_ulogic;
  subtype wired_flags is (wired_or) std_ulogic_vector;

  function single_owner(drivers : integer_vector) return integer;
  subtype owner_t is single_owner integer range -1 to 15;

  subtype grant_t is integer range -1 to 15;

  type word_array is array (natural range <>) of std_ulogic_vector;

  function one_slot(index, count : natural; value : std_ulogic) return std_ulogic_vector;
  function next_grant(requests : std_ulogic_vector; last : integer) return integer;
end package bus_pkg;

package body bus_pkg is
  function wired_or(drivers : std_ulogic_vector) return std_ulogic is
    variable seen_low : boolean := false;
  begin
    for i in drivers'range loop
      case drivers(i) is
        when '1' | 'H' => return '1';
        when '0' | 'L' => seen_low := true;
        when 'Z' => null;
        when others => return 'X';
      end case;
    end loop;
    if seen_low then
      return '0';
    end if;
    return 'L';
  end function;

  function single_owner(drivers : integer_vector) return integer is
  begin
    if drivers'length = 0 then
      return -1;
    end if;
    for i in drivers'range loop
      if drivers(i) /= drivers(drivers'left) then
        report "bus contention between owners " & integer'image(drivers(i))
          & " and " & integer'image(drivers(drivers'left)) severity error;
        return -1;
      end if;
    end loop;
    return drivers(drivers'left);
  end function;

  function one_slot(index, count : natural; value : std_ulogic) return std_ulogic_vector is
    variable v : std_ulogic_vector(count - 1 downto 0) := (others => 'Z');
  begin
    v(index) := value;
    return v;
  end function;

  function next_grant(requests : std_ulogic_vector; last : integer) return integer is
    constant n : positive := requests'length;
    alias req : std_ulogic_vector(n - 1 downto 0) is requests;
    variable candidate : natural;
  begin
    for step in 1 to n loop
      candidate := (last + step) mod n;
      if req(candidate) = '1' then
        return candidate;
      end if;
    end loop;
    return -1;
  end function;
end package body bus_pkg;
