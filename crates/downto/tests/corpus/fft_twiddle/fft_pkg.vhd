library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
use ieee.math_complex.all;

package fft_pkg is
  constant COEF_BITS : positive;
  constant TWO_PI    : real;

  type coef_t is record
    re : signed;
    im : signed;
  end record;
  type coef_array is array (natural range <>) of coef_t;
  subtype coef16_array is coef_array(open)(re(15 downto 0), im(15 downto 0));

  type mult_style_t is (four_mult, three_mult);

  function log2(n : positive) return natural;
  function twiddle(k, n : natural) return complex;
  function quantise(x : real; bits : positive) return signed;
  function make_twiddles(points, bits : positive) return coef_array;

  function bit_reverse generic (WIDTH : positive) parameter (x : natural) return natural;

  function pick generic (
    type elem_t;
    function better(l, r : elem_t) return boolean
  ) parameter (a, b : elem_t) return elem_t;

  procedure swap_if generic (type elem_t) parameter (
    cond        : boolean;
    variable a  : inout elem_t;
    variable b  : inout elem_t
  );
end package fft_pkg;

package body fft_pkg is
  constant COEF_BITS : positive := 16;
  constant TWO_PI    : real     := 2.0 * MATH_PI;

  function log2(n : positive) return natural is
    variable bits  : natural  := 0;
    variable reach : positive := 1;
  begin
    while reach < n loop
      reach := reach * 2;
      bits  := bits + 1;
    end loop;
    return bits;
  end function;

  function twiddle(k, n : natural) return complex is
  begin
    return exp(complex'(0.0, -TWO_PI * real(k) / real(n)));
  end function;

  function quantise(x : real; bits : positive) return signed is
    constant SCALE : real := 2.0 ** (bits - 1) - 1.0;
  begin
    return to_signed(integer(round(x * SCALE)), bits);
  end function;

  function make_twiddles(points, bits : positive) return coef_array is
    variable rom : coef_array(0 to points / 2 - 1)(re(bits - 1 downto 0), im(bits - 1 downto 0));
    variable w   : complex;
  begin
    for k in rom'range loop
      w := twiddle(k, points);
      rom(k).re := quantise(w.re, bits);
      rom(k).im := quantise(w.im, bits);
    end loop;
    return rom;
  end function;

  function bit_reverse generic (WIDTH : positive) parameter (x : natural) return natural is
    constant v : unsigned(WIDTH - 1 downto 0) := to_unsigned(x, WIDTH);
    variable r : unsigned(WIDTH - 1 downto 0);
  begin
    for i in v'range loop
      r(i) := v(WIDTH - 1 - i);
    end loop;
    return to_integer(r);
  end function;

  function pick generic (
    type elem_t;
    function better(l, r : elem_t) return boolean
  ) parameter (a, b : elem_t) return elem_t is
  begin
    if better(b, a) then
      return b;
    end if;
    return a;
  end function;

  procedure swap_if generic (type elem_t) parameter (
    cond        : boolean;
    variable a  : inout elem_t;
    variable b  : inout elem_t
  ) is
    variable t : elem_t;
  begin
    if cond then
      t := a;
      a := b;
      b := t;
    end if;
  end procedure;
end package body fft_pkg;
