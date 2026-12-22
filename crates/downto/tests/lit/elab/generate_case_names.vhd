-- The choices of a case generate statement whose expression names an element,
-- an indexed element or a slice of an object, an alias of one, or such a name
-- in parentheses, give each value of that name's subtype (LRM 6.4.1, 11.8):
-- by 6.4.1 each subelement and each slice of an object is an object too.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant r : rec = (f => 1)
-- CHECK-NEXT:   constant a : arr(0 to 1) = (2, 3) (0 to 1)
-- CHECK-NEXT:   constant b : arr2(0 to 3) = "0110" (0 to 3)
-- CHECK-NEXT:   by_element: case generate, alternative 1
-- CHECK-NEXT:   by_index: case generate, alternative 2
-- CHECK-NEXT:   by_paren: case generate, alternative 1
-- CHECK-NEXT:   by_alias: case generate, alternative 2
-- CHECK-NEXT:   by_slice: case generate, alternative 2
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
    when 2 to 3 =>
  end generate;
  by_index : case a(1) generate
    when 0 | 1 | 2 =>
    when 3 =>
  end generate;
  by_paren : case (r.f) generate
    when 0 to 3 =>
  end generate;
  by_alias : case al generate
    when 0 to 1 =>
    when 2 to 3 =>
  end generate;
  by_slice : case b(1 to 2) generate
    when "00" | "01" | "10" =>
    when "11" =>
  end generate;
end architecture;
