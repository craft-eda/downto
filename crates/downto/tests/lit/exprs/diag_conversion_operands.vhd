-- The operand of a type conversion has a type of its own, so null, an allocator,
-- an aggregate and a string literal are excluded, a bit string literal with
-- them, in parentheses or not (LRM 9.3.6, 9.3.2, 12.5).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:127..132: error[DT0323]: a string literal cannot be the operand of a type conversion, here to string, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NEXT: t.vhd:176..181: error[DT0323]: a bit string literal cannot be the operand of a type conversion, here to bit_vector, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NEXT: t.vhd:226..232: error[DT0323]: a string literal cannot be the operand of a type conversion, here to bit_vector, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NEXT: t.vhd:259..265: error[DT0323]: an aggregate cannot be the operand of a type conversion, here to r, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NEXT: t.vhd:362..366: error[DT0323]: null cannot be the operand of a type conversion, here to a, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NEXT: t.vhd:380..391: error[DT0323]: an allocator cannot be the operand of a type conversion, here to a, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NEXT: t.vhd:406..421: error[DT0323]: an allocator cannot be the operand of a type conversion, here to a, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type a is access integer;
  type r is record
    x, y : integer;
  end record;
  constant c1 : string := string("abc");
  constant c2 : bit_vector := bit_vector(x"ab");
  constant c3 : bit_vector := bit_vector(("0101"));
  constant c5 : r := r((1, 2));
  procedure q;
end;
package body p is
  procedure q is
    variable v : a;
  begin
    v := a(null);
    v := a(new integer);
    v := a((new integer'(3)));
  end;
end;
