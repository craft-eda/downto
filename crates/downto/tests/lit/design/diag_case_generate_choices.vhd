-- A case generate statement with an error of its choices generates nothing,
-- so that error is the reason (DS-12, LRM 11.8), and so is one of the type of
-- its expression, also where the expression is an object without a value or
-- an attribute the tool does not evaluate. Without an error the attribute is
-- the reason. Such an error is none for the selector of a case statement
-- (LRM 10.9).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: what generate statement missing generates: error, DT0438 at t.vhd:{{[0-9.]+}}: value 3 of the subtype integer range 0 to 3 of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: unknown 3: what generate statement twice generates: error, DT0439 at t.vhd:{{[0-9.]+}}: value 3 is given by more than one choice of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: unknown 4: what generate statement outside generates: error, DT0440 at t.vhd:{{[0-9.]+}}: choice value 4 is not a value of the subtype integer range 0 to 3 of the expression of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: unknown 5: what generate statement signal_type generates: error, DT0343 at t.vhd:{{[0-9.]+}}: the expression of a case generate statement is of type real: it must be discrete, or a one-dimensional array of elements of a character type (LRM 11.8)
-- CHECK-NEXT: unknown 6: what generate statement attribute_type generates: error, DT0343 at t.vhd:{{[0-9.]+}}: the expression of a case generate statement is of type pair: it must be discrete, or a one-dimensional array of elements of a character type (LRM 11.8)
-- CHECK-NEXT: unknown 7: what generate statement attribute_only generates: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generate statement attribute_only generates is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: constant n : type 0 = 3 at
-- CHECK-NEXT: signal a : type 1, unresolved at
-- CHECK-NEXT: signal b : type 1, unresolved at
-- CHECK-NEXT: signal c : type 1, unresolved at
-- CHECK-NEXT: signal d : type 1, unresolved at
-- CHECK-NEXT: signal e : type 1, unresolved at
-- CHECK-NEXT: signal f : type 1, unresolved at
-- CHECK-NEXT: signal r : type 2, unresolved at
-- CHECK-NEXT: block 1 missing in 0: unknown 2 at
-- CHECK-NEXT: block 2 twice in 0: unknown 3 at
-- CHECK-NEXT: block 3 outside in 0: unknown 4 at
-- CHECK-NEXT: block 4 signal_type in 0: unknown 5 at
-- CHECK-NEXT: block 5 attribute_type in 0: unknown 6 at
-- CHECK-NEXT: block 6 attribute_only in 0: unknown 7 at
-- CHECK-NEXT: process statement in block 0: process at
-- CHECK-NEXT: case unknown 0
-- CHECK-NEXT: when 1
-- CHECK-NEXT: null
-- CHECK-NEXT: case unknown 1
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: wait
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0438]: value 3 of the subtype integer range 0 to 3 of this expression is given by no choice (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0439]: value 3 is given by more than one choice of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0440]: choice value 4 is not a value of the subtype integer range 0 to 3 of the expression of this case generate statement (LRM 11.8) (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0343]: the expression of a case generate statement is of type real: it must be discrete, or a one-dimensional array of elements of a character type (LRM 11.8)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0343]: the expression of a case generate statement is of type pair: it must be discrete, or a one-dimensional array of elements of a character type (LRM 11.8)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what generate statement attribute_only generates is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0343]: the expression of a case is of type pair: it must be discrete, or a one-dimensional array of elements of a character type (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type pair is record
    x : integer;
  end record;
  constant n : integer range 0 to 3 := 3;
  signal a, b, c, d, e, f : bit;
  signal r : real;
  attribute lev : integer;
  attribute lev of a : signal is 2;
  attribute two : pair;
  attribute two of a : signal is (x => 2);
begin
  missing : case n generate
    when 0 to 2 => a <= '1';
  end generate;
  twice : case n generate
    when 3 => b <= '1';
    when 3 => b <= '0';
    when others =>
  end generate;
  outside : case n generate
    when 4 => c <= '1';
    when others =>
  end generate;
  signal_type : case r generate
    when others => d <= '1';
  end generate;
  attribute_type : case a'two generate
    when others => e <= '1';
  end generate;
  attribute_only : case a'lev generate
    when 1 => f <= '1';
    when others =>
  end generate;
  statement : process
  begin
    case a'lev is
      when 1 => null;
    end case;
    case a'two is
      when others => null;
    end case;
    wait;
  end process;
end architecture;
