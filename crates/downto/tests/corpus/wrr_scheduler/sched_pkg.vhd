-- Weights, credits and round-robin selection helpers for a weighted
-- round-robin scheduler.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package sched_pkg is
  subtype weight_t is natural range 0 to 15;
  type weight_array_t is array (natural range <>) of weight_t;

  -- Position, counted from the left, of the first set bit at or after
  -- START, wrapping around; -1 when no bit is set.
  function rr_pick (eligible : std_ulogic_vector; start : natural) return integer;

  function one_hot (index, width : natural) return std_ulogic_vector;

  function sum (w : weight_array_t) return natural;

  -- A weight table of N entries cycling through 4, 3, 2, 1.
  function falling_weights (n : positive) return weight_array_t;
end package sched_pkg;

package body sched_pkg is
  function rr_pick (eligible : std_ulogic_vector; start : natural) return integer is
    constant N       : natural := eligible'length;
    alias e          : std_ulogic_vector(0 to N - 1) is eligible;
    variable rotated : std_ulogic_vector(0 to N - 1);
  begin
    -- Rotate so that START lands at position 0, then take the first set bit.
    rotated := e rol (start mod N);
    for i in rotated'range loop
      if rotated(i) = '1' then
        return (i + start) mod N;
      end if;
    end loop;
    return -1;
  end function rr_pick;

  function one_hot (index, width : natural) return std_ulogic_vector is
    variable v : std_ulogic_vector(0 to width - 1) := (others => '0');
  begin
    v(index) := '1';
    return v;
  end function one_hot;

  function sum (w : weight_array_t) return natural is
    variable s : natural := 0;
  begin
    for i in w'range loop
      s := s + w(i);
    end loop;
    return s;
  end function sum;

  function falling_weights (n : positive) return weight_array_t is
    variable w : weight_array_t(0 to n - 1);
  begin
    for i in w'range loop
      w(i) := 4 - (i mod 4);
    end loop;
    return w;
  end function falling_weights;
end package body sched_pkg;
