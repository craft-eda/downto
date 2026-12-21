-- An explicit "+" with the profile of the predefined one hides it (LRM
-- 12.3), so the operator resolves to the explicit declaration, also with
-- literal operands, which convert to T (LRM 9.3.6). Both reference tools
-- accept the design.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 58..64 0 to 9 : universal_integer range
-- CHECK-NEXT: 58..59 0 : universal_integer
-- CHECK-NEXT: 63..64 9 : universal_integer
-- CHECK-NEXT: 116..117 a : work.e(a).t
-- CHECK-NEXT: 144..145 1 : work.e(a).t (from universal_integer)
-- CHECK-NEXT: 167..172 x + x : work.e(a).t via work.e(a)."+"
-- CHECK-NEXT: 167..168 x : work.e(a).t
-- CHECK-NEXT: 171..172 x : work.e(a).t
-- CHECK-NEXT: 194..199 1 + 2 : work.e(a).t via work.e(a)."+"
-- CHECK-NEXT: 194..195 1 : work.e(a).t (from universal_integer)
-- CHECK-NEXT: 198..199 2 : work.e(a).t (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type t is range 0 to 9;
  function "+"(a, b : t) return t is begin return a; end;
  constant x : t := 1;
  constant y : t := x + x;
  constant z : t := 1 + 2;
begin
end;
