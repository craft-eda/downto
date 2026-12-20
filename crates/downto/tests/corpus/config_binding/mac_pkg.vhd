-- Shared types for the multiply-accumulate engine and its parts.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package mac_pkg is
  -- Element subtype left open: each use constrains it.
  type operand_array_t is array (natural range <>) of unsigned;

  function ceil_log2 (n : positive) return natural;
  function result_width (width, terms : positive) return positive;
  function dot (a, b : operand_array_t) return natural;
end package mac_pkg;

package body mac_pkg is
  function ceil_log2 (n : positive) return natural is
    variable bits  : natural  := 0;
    variable reach : positive := 1;
  begin
    while reach < n loop
      reach := reach * 2;
      bits  := bits + 1;
    end loop;
    return bits;
  end function ceil_log2;

  function result_width (width, terms : positive) return positive is
  begin
    return 2 * width + ceil_log2(terms);
  end function result_width;

  function dot (a, b : operand_array_t) return natural is
    variable acc : natural := 0;
  begin
    assert a'length = b'length report "dot: length mismatch" severity failure;
    for i in a'range loop
      acc := acc + to_integer(a(i)) * to_integer(b(i - a'low + b'low));
    end loop;
    return acc;
  end function dot;
end package body mac_pkg;
