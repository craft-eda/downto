-- Shared declarations of the reorder buffer and its testbench.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package rob_pkg is
  -- State of one reorder buffer slot.
  type slot_state_t is (FREE, WAITING, DONE);
  type slot_state_vector is array (natural range <>) of slot_state_t;

  function count_state (states : slot_state_vector; which : slot_state_t) return natural;
  function state_image (states : slot_state_vector) return string;

  -- A response as it arrives from the memory side.
  type response_t is record
    tag  : natural;
    data : std_ulogic_vector(31 downto 0);
  end record response_t;

  type response_vector is array (natural range <>) of response_t;

  -- Deterministic payload of a tag issued as the n-th request.
  function payload (seq_no : natural) return std_ulogic_vector;
end package rob_pkg;

package body rob_pkg is
  function count_state (states : slot_state_vector; which : slot_state_t) return natural is
    variable n : natural := 0;
  begin
    for i in states'range loop
      if states(i) = which then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function count_state;

  function state_image (states : slot_state_vector) return string is
    variable text : string(1 to states'length);
    variable k    : positive := 1;
  begin
    for i in states'range loop
      case states(i) is
        when FREE    => text(k) := '.';
        when WAITING => text(k) := 'w';
        when DONE    => text(k) := 'D';
      end case;
      k := k + 1;
    end loop;
    return text;
  end function state_image;

  function payload (seq_no : natural) return std_ulogic_vector is
    variable x : unsigned(31 downto 0);
  begin
    x := to_unsigned(seq_no, 32);
    x := (x(15 downto 0) & x(31 downto 16)) xor x"9E3779B9";
    x := x + shift_left(x, 3) + to_unsigned(seq_no * 13, 32);
    return std_ulogic_vector(x);
  end function payload;
end package body rob_pkg;
