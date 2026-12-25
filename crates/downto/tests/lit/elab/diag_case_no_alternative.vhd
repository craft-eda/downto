-- Every value a case generate statement's expression can have is given by a
-- choice (LRM 11.8), so a value that no choice gives is DT0438 also where the
-- value of the call is one that a choice gives.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   by_call: not elaborated
-- CHECK-NEXT:   by_string: not elaborated
-- CHECK-NEXT:   chosen: not elaborated
-- CHECK-NEXT: t.vhd:272..276: error[DT0438]: values -2147483648 to 0 of the subtype integer of this expression are given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:335..339: error[DT0438]: the choices give 1 of the 65536 values of length 2 of this expression, without others (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:398..402: error[DT0438]: values -2147483648 to 2 of the subtype integer of this expression are given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural := 3);
end entity;
architecture rtl of top is
  function f(x : integer) return integer is
  begin
    return x;
  end function;
  function s(x : integer) return string is
  begin
    return "ab";
  end function;
begin
  by_call : case f(n) generate
    when 1 =>
  end generate;
  by_string : case s(n) generate
    when "xy" =>
  end generate;
  chosen : case f(n) generate
    when 3 =>
  end generate;
end architecture;
