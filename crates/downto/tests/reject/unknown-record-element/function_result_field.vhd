library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package div_pkg is
  type quot_rem_t is record
    quotient  : natural;
    remainder : natural;
  end record;
  function divide(n, d : positive) return quot_rem_t;
end package div_pkg;

package body div_pkg is
  function divide(n, d : positive) return quot_rem_t is
    variable r : quot_rem_t;
  begin
    r.quotient  := n / d;
    r.remainder := n mod d;
    r.valid     := true;
    return r;
  end function;
end package body div_pkg;

use work.div_pkg.all;

entity baud_split is
  generic (CLOCK_HZ : positive := 48_000_000; BAUD : positive := 115_200);
end entity baud_split;

architecture rtl of baud_split is
  constant SPLIT : quot_rem_t := divide(CLOCK_HZ, BAUD);
begin
end architecture rtl;
