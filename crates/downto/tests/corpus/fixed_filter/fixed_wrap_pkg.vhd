-- A second instance of the fixed-point package whose default arithmetic
-- truncates and wraps, as a phase or modular accumulator needs.
library ieee;
use ieee.fixed_float_types.all;

package fixed_wrap_pkg is new ieee.fixed_generic_pkg
  generic map (
    fixed_round_style    => fixed_truncate,
    fixed_overflow_style => fixed_wrap,
    fixed_guard_bits     => 0,
    no_warning           => true
  );
