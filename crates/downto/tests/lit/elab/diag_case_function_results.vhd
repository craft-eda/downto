-- A function call in a case generate statement has the values of the
-- subtype that the return type mark denotes (LRM 11.8): a value that no
-- choice gives is DT0438 whatever the value of the call, so a call of a
-- function that returns INTEGER or STRING needs others.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   by_type: not elaborated
-- CHECK-NEXT:   with_others: case generate, alternative 1
-- CHECK-NEXT:   by_subtype: case generate, alternative 2
-- CHECK-NEXT:   missing: not elaborated
-- CHECK-NEXT:   outside: not elaborated
-- CHECK-NEXT:   array_of_subtype: case generate, alternative 2
-- CHECK-NEXT:   longer: not elaborated
-- CHECK-NEXT: t.vhd:433..437: error[DT0438]: values -2147483648 to 2 of the subtype integer of this expression are given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:661..667: error[DT0438]: value 2 of the subtype small of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:774..775: error[DT0440]: choice value 4 is not a value of the subtype small of the expression of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:955..960: error[DT0440]: this choice has 3 elements, so it is no value of the subtype of the expression, which has 2 (LRM 11.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural := 3);
end entity;
architecture rtl of top is
  subtype small is natural range 0 to 3;
  subtype pair is bit_vector(0 to n - 2);
  function f(x : integer) return integer is
  begin
    return x;
  end function;
  function g(x : integer) return small is
  begin
    return x;
  end function;
  function b(x : integer) return pair is
  begin
    return "10";
  end function;
begin
  by_type : case f(n) generate
    when 3 =>
  end generate;
  with_others : case f(n) generate
    when 3 =>
    when others =>
  end generate;
  by_subtype : case g(n) generate
    when 0 to 2 =>
    when 3 =>
  end generate;
  missing : case (g(n)) generate
    when 0 | 1 | 3 =>
  end generate;
  outside : case g(n) generate
    when 0 to 3 =>
    when 4 =>
  end generate;
  array_of_subtype : case b(n) generate
    when "00" | "01" =>
    when "10" | "11" =>
  end generate;
  longer : case b(n) generate
    when "10" =>
    when "100" =>
    when others =>
  end generate;
end architecture;
