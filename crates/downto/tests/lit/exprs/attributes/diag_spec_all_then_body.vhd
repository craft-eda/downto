-- A subprogram body without a separate declaration declares its
-- subprogram (LRM 4.3), so it may not follow a specification for all
-- functions (LRM 7.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 100..101 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 153..154 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:114..115: error[DT0331]: function f is declared after an attribute specification for all or others of class function
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
end;
package body p is
  attribute pin : integer;
  attribute pin of all : function is 1;
  function f return integer is
  begin
    return 1;
  end function;
end;
