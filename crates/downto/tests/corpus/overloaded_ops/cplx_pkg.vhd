library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package cplx_pkg is
  type cplx is record
    re : signed;
    im : signed;
  end record;
  subtype cplx16 is cplx(re(15 downto 0), im(15 downto 0));

  function to_cplx(re, im : integer; width : positive := 16) return cplx;
  function width_of(a : cplx) return natural;
  function resize(a : cplx; width : positive) return cplx;

  function "+"(l, r : cplx) return cplx;
  function "-"(l, r : cplx) return cplx;
  function "-"(a : cplx) return cplx;
  function "*"(l, r : cplx) return cplx;
  function "*"(l : cplx; r : integer) return cplx;
  function "*"(l : integer; r : cplx) return cplx;
  function "="(l, r : cplx) return boolean;
  function "abs"(a : cplx) return unsigned;

  function conj(a : cplx) return cplx;
  function scale(a : cplx; shift : natural := 1; round : boolean := true) return cplx;
  function unit(width : positive) return cplx;
  function unit(width : positive) return signed;
  function to_string(a : cplx) return string;
end package cplx_pkg;

package body cplx_pkg is
  function to_cplx(re, im : integer; width : positive := 16) return cplx is
  begin
    return (re => to_signed(re, width), im => to_signed(im, width));
  end function;

  function width_of(a : cplx) return natural is
  begin
    return maximum(a.re'length, a.im'length);
  end function;

  function resize(a : cplx; width : positive) return cplx is
  begin
    return (re => resize(a.re, width), im => resize(a.im, width));
  end function;

  function "+"(l, r : cplx) return cplx is
    constant W : positive := maximum(width_of(l), width_of(r)) + 1;
  begin
    return (re => resize(l.re, W) + resize(r.re, W), im => resize(l.im, W) + resize(r.im, W));
  end function;

  function "-"(l, r : cplx) return cplx is
  begin
    return l + (-r);
  end function;

  function "-"(a : cplx) return cplx is
    constant W : positive := width_of(a) + 1;
  begin
    return (re => -resize(a.re, W), im => -resize(a.im, W));
  end function;

  function "*"(l, r : cplx) return cplx is
    constant W : positive := width_of(l) + width_of(r) + 1;
    variable rr, ii, ri, ir : signed(width_of(l) + width_of(r) - 1 downto 0);
  begin
    rr := l.re * r.re;
    ii := l.im * r.im;
    ri := l.re * r.im;
    ir := l.im * r.re;
    return (re => resize(rr, W) - resize(ii, W), im => resize(ri, W) + resize(ir, W));
  end function;

  function "*"(l : cplx; r : integer) return cplx is
  begin
    return l * to_cplx(r, 0, 32);
  end function;

  function "*"(l : integer; r : cplx) return cplx is
  begin
    return r * l;
  end function;

  function "="(l, r : cplx) return boolean is
    constant W : positive := maximum(width_of(l), width_of(r));
  begin
    return resize(l.re, W) = resize(r.re, W) and resize(l.im, W) = resize(r.im, W);
  end function;

  function "abs"(a : cplx) return unsigned is
    constant W : positive := width_of(a) + 1;
  begin
    return unsigned(abs resize(a.re, W)) + unsigned(abs resize(a.im, W));
  end function;

  function conj(a : cplx) return cplx is
  begin
    return (re => resize(a.re, a.re'length + 1), im => -resize(a.im, a.im'length + 1));
  end function;

  function scale(a : cplx; shift : natural := 1; round : boolean := true) return cplx is
    variable bias : signed(a.re'range) := (others => '0');
  begin
    if round and shift > 0 then
      bias(bias'low + shift - 1) := '1';
    end if;
    return (re => shift_right(a.re + bias, shift), im => shift_right(a.im + bias, shift));
  end function;

  function unit(width : positive) return cplx is
  begin
    return to_cplx(1, 0, width);
  end function;

  function unit(width : positive) return signed is
  begin
    return to_signed(1, width);
  end function;

  function to_string(a : cplx) return string is
  begin
    return integer'image(to_integer(a.re)) & "+" & integer'image(to_integer(a.im)) & "i";
  end function;
end package body cplx_pkg;
