library ieee;
use ieee.std_logic_1164.all;

package lfsr_pkg is
  subtype tap_list is integer_vector;

  -- Maximal-length Fibonacci taps (1-based bit positions) for common widths.
  function taps_for(width : positive) return tap_list;
  function tap_mask(width : positive) return std_ulogic_vector;
  function next_state(state : std_ulogic_vector; mask : std_ulogic_vector) return std_ulogic_vector;
  function period(width : positive) return natural;
end package lfsr_pkg;

package body lfsr_pkg is
  function taps_for(width : positive) return tap_list is
  begin
    case width is
      when 3 | 4 | 6 | 7 | 15 | 22 => return (width, width - 1);
      when 5 | 11 | 21 | 29 => return (width, width - 2);
      when 8 => return (8, 6, 5, 4);
      when 16 => return (16, 15, 13, 4);
      when 24 => return (24, 23, 22, 17);
      when 32 => return (32, 22, 2, 1);
      when others =>
        report "no tap table entry for width " & integer'image(width) severity failure;
        return (1 => width);
    end case;
  end function;

  function tap_mask(width : positive) return std_ulogic_vector is
    constant taps : tap_list := taps_for(width);
    variable mask : std_ulogic_vector(width - 1 downto 0) := (others => '0');
  begin
    for i in taps'range loop
      mask(taps(i) - 1) := '1';
    end loop;
    return mask;
  end function;

  function next_state(state : std_ulogic_vector; mask : std_ulogic_vector) return std_ulogic_vector is
    variable feedback : std_ulogic := '0';
  begin
    for i in state'range loop
      if mask(i) = '1' then
        feedback := feedback xor state(i);
      end if;
    end loop;
    return state(state'high - 1 downto state'low) & feedback;
  end function;

  function period(width : positive) return natural is
  begin
    return 2 ** width - 1;
  end function;
end package body lfsr_pkg;
