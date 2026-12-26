-- A qualified expression, an object, a concatenation and a numeric literal have a
-- type without the conversion around them, so each may be its operand (LRM
-- 9.3.6).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
package p is
  type a is access integer;
  type bits is array (natural range <>) of bit;
  constant c0 : bit_vector(0 to 1) := "01";
  constant c1 : string := string(string'("abc"));
  constant c2 : bits := bits(bit_vector'(x"ab"));
  constant c3 : bits := bits((c0));
  constant c4 : bits := bits(c0 & "01");
  constant c5 : integer := integer(1.5);
  constant c6 : real := real((3));
  procedure q;
end;
package body p is
  procedure q is
    variable v, w : a;
  begin
    v := a(w);
    v := a(a'(null));
  end;
end;
