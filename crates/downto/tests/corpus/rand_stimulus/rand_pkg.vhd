-- Random stimulus helpers: a protected generator built on ieee.math_real
-- uniform, and generic subprograms that work on any element type.
library ieee;
use ieee.math_real.all;

package rand_pkg is
  type rng_t is protected
    procedure seed (s1, s2 : positive);
    impure function uniform01 return real;
    impure function int_in (lo, hi : integer) return integer;
    impure function chance (percent : natural) return boolean;
    impure function draws return natural;
  end protected rng_t;

  -- Generic subprograms.
  function choose
    generic (type item_t)
    parameter (if_false, if_true : item_t; condition : boolean) return item_t;

  procedure swap
    generic (type item_t)
    parameter (variable a, b : inout item_t);

  function clamp
    generic (
      type t;
      function "<" (l, r : t) return boolean is <>)
    parameter (x, lo, hi : t) return t;

  function max_of
    generic (
      type t;
      function ">" (l, r : t) return boolean is <>)
    parameter (a, b : t) return t;

  -- A histogram of small integers, for distribution checks.
  type histogram_t is array (natural range <>) of natural;
  function total (h : histogram_t) return natural;
end package rand_pkg;

package body rand_pkg is
  type rng_t is protected body
    variable s1_v : positive := 17;
    variable s2_v : positive := 4211;
    variable n    : natural  := 0;

    procedure seed (s1, s2 : positive) is
    begin
      s1_v := s1;
      s2_v := s2;
      n    := 0;
    end procedure seed;

    impure function uniform01 return real is
      variable r : real;
    begin
      uniform(s1_v, s2_v, r);
      n := n + 1;
      return r;
    end function uniform01;

    impure function int_in (lo, hi : integer) return integer is
      variable r : real;
    begin
      r := uniform01;
      return lo + integer(floor(r * real(hi - lo + 1)));
    end function int_in;

    impure function chance (percent : natural) return boolean is
    begin
      return uniform01 * 100.0 < real(percent);
    end function chance;

    impure function draws return natural is
    begin
      return n;
    end function draws;
  end protected body rng_t;

  function choose
    generic (type item_t)
    parameter (if_false, if_true : item_t; condition : boolean) return item_t is
  begin
    if condition then
      return if_true;
    end if;
    return if_false;
  end function choose;

  procedure swap
    generic (type item_t)
    parameter (variable a, b : inout item_t) is
    variable tmp : item_t;
  begin
    tmp := a;
    a   := b;
    b   := tmp;
  end procedure swap;

  function clamp
    generic (
      type t;
      function "<" (l, r : t) return boolean is <>)
    parameter (x, lo, hi : t) return t is
  begin
    if x < lo then
      return lo;
    elsif hi < x then
      return hi;
    end if;
    return x;
  end function clamp;

  function max_of
    generic (
      type t;
      function ">" (l, r : t) return boolean is <>)
    parameter (a, b : t) return t is
  begin
    if a > b then
      return a;
    end if;
    return b;
  end function max_of;

  function total (h : histogram_t) return natural is
    variable sum : natural := 0;
  begin
    for i in h'range loop
      sum := sum + h(i);
    end loop;
    return sum;
  end function total;
end package body rand_pkg;
