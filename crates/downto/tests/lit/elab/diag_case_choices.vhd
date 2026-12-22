-- The choices of a case generate statement give each value of the subtype
-- of an object name, or else of the type, once and only once, and no other
-- value (LRM 11.8): a value given by no choice is DT0438, by two DT0439, a
-- choice outside the domain DT0440. For a character array that is not a
-- name, the choices and the value have one length (DT0441). A statement
-- with a fault represents no block.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : integer range 0 to 3 = 2
-- CHECK-NEXT:   generic mode : string(1 to 3) = "abc" (1 to 3)
-- CHECK-NEXT:   generic text16 : string(1 to 16) = "abcdefghijklmnop" (1 to 16)
-- CHECK-NEXT:   constant st : state = run
-- CHECK-NEXT:   missing: not elaborated
-- CHECK-NEXT:   twice: not elaborated
-- CHECK-NEXT:   outside: not elaborated
-- CHECK-NEXT:   longer: not elaborated
-- CHECK-NEXT:   wide: not elaborated
-- CHECK-NEXT:   lengths: not elaborated
-- CHECK-NEXT:   value_length: not elaborated
-- CHECK-NEXT:   repeated: not elaborated
-- CHECK-NEXT:   incomplete: not elaborated
-- CHECK-NEXT:   shorter: not elaborated
-- CHECK-NEXT:   long: not elaborated
-- CHECK-NEXT: t.vhd:275..276: error[DT0438]: value 3 of the subtype integer range 0 to 3 of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:393..404: error[DT0439]: value run is given by more than one choice of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:480..481: error[DT0440]: choice value 4 is not a value of the subtype integer range 0 to 3 of the expression of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:558..564: error[DT0440]: this choice has 4 elements, so it is no value of the subtype of the expression, which has 3 (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:617..622: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:684..693: error[DT0441]: the value of this expression has 3 elements and the choices 2 (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:729..734: error[DT0441]: this choice has 3 elements and the first choice 2; the choices of a case generate statement have one length (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:795..805: error[DT0441]: the value of this expression has 4 elements and the choices 3 (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:927..932: error[DT0439]: this value is given by more than one choice of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:991..995: error[DT0438]: the choices give 2 of the 16777216 values of length 3 of this expression, without others (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:1110..1114: error[DT0441]: this choice has 2 elements and the first choice 3; the choices of a case generate statement have one length (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:1167..1173: error[DT0438]: the choices give 1 of the 256**16 values of length 16 of this expression, without others (LRM 11.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural range 0 to 3 := 2; mode : string(1 to 3) := "abc";
           text16 : string(1 to 16) := "abcdefghijklmnop");
end entity;
architecture rtl of top is
  type state is (idle, run, stop);
  constant st : state := run;
begin
  missing : case n generate
    when 0 | 1 =>
    when 2 =>
  end generate;
  twice : case st generate
    when idle | run =>
    when run to stop =>
  end generate;
  outside : case n generate
    when 0 to 3 =>
    when 4 =>
  end generate;
  longer : case mode generate
    when "abc" =>
    when "wxyz" =>
    when others =>
  end generate;
  wide : case n + 0 generate
    when 0 to 3 =>
  end generate;
  lengths : case mode & "" generate
    when "ab" =>
    when "abc" =>
    when others =>
  end generate;
  value_length : case mode & "d" generate
    when "abc" =>
    when others =>
  end generate;
  repeated : case mode generate
    when "abc" =>
    when "abc" =>
    when others =>
  end generate;
  incomplete : case mode generate
    when "abc" | "xyz" =>
  end generate;
  shorter : case mode & "" generate
    when "abc" =>
    when "ab" =>
    when others =>
  end generate;
  long : case text16 generate
    when "abcdefghijklmnop" =>
  end generate;
end architecture;
