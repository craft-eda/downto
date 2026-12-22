-- A value of the subtype of an element, an indexed element, a slice or an
-- alias of an object, with or without parentheses, that no choice gives is
-- DT0438, and a choice of another length than such a slice is DT0440 (LRM
-- 6.4.1, 11.8).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant r : rec = (f => 1)
-- CHECK-NEXT:   constant a : arr(0 to 1) = (2, 3) (0 to 1)
-- CHECK-NEXT:   constant b : arr2(0 to 3) = "0110" (0 to 3)
-- CHECK-NEXT:   by_element: not elaborated
-- CHECK-NEXT:   by_index: case generate, alternative 2
-- CHECK-NEXT:   by_paren: not elaborated
-- CHECK-NEXT:   by_alias: not elaborated
-- CHECK-NEXT:   by_slice: not elaborated
-- CHECK-NEXT: t.vhd:368..371: error[DT0438]: value 3 of the subtype small of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:532..537: error[DT0438]: value 3 of the subtype small of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:600..602: error[DT0438]: value 3 of the subtype small of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:745..750: error[DT0440]: this choice has 3 elements, so it is no value of the subtype of the expression, which has 2 (LRM 11.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  subtype small is integer range 0 to 3;
  type rec is record
    f : small;
  end record;
  type arr is array (0 to 1) of small;
  type arr2 is array (0 to 3) of bit;
  constant r : rec := (f => 1);
  constant a : arr := (2, 3);
  constant b : arr2 := "0110";
  alias al : small is a(0);
begin
  by_element : case r.f generate
    when 0 to 1 =>
    when 2 =>
  end generate;
  by_index : case a(1) generate
    when 0 | 1 | 2 =>
    when 3 =>
  end generate;
  by_paren : case (r.f) generate
    when 0 to 2 =>
  end generate;
  by_alias : case al generate
    when 0 to 1 =>
    when 2 =>
  end generate;
  by_slice : case b(1 to 2) generate
    when "00" | "01" | "10" =>
    when "11" | "111" =>
  end generate;
end architecture;
