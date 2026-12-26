-- A selector that is an attribute or an external name is unknown because the
-- tool does not evaluate it. Choices that leave a value out, or a selector of
-- a type no case statement takes, are errors at the same place and not the
-- reason. An error in the name itself is (DS-12, LRM 8.6, 8.7, 10.9).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: unknown 0: a name of the sensitivity list: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a name of the sensitivity list is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the selector: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 4: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 5: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 6: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 7: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 8: what a choice of the case statement stands for: error, DT0206 at t.vhd:{{[0-9.]+}}: no attribute missing is visible
-- CHECK-NEXT: unknown 9: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 10: a name of the sensitivity list: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a name of the sensitivity list is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 11: the selector of the case statement: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: signal n : type 0, unresolved at
-- CHECK-NEXT: signal w : type 1, unresolved at
-- CHECK-NEXT: signal q : type 2, unresolved at
-- CHECK-NEXT: process a in block 0: assignment on unknown 0 at
-- CHECK-NEXT: case unknown 1
-- CHECK-NEXT: when 1
-- CHECK-NEXT: q <= '1'
-- CHECK-NEXT: process b in block 0: process at
-- CHECK-NEXT: case unknown 2
-- CHECK-NEXT: when 1
-- CHECK-NEXT: null
-- CHECK-NEXT: case unknown 3
-- CHECK-NEXT: when 1
-- CHECK-NEXT: null
-- CHECK-NEXT: case unknown 4
-- CHECK-NEXT: when 1
-- CHECK-NEXT: null
-- CHECK-NEXT: case unknown 5
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: case unknown 6
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: case unknown 7
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: unknown 8
-- CHECK-NEXT: case unknown 9
-- CHECK-NEXT: when 1
-- CHECK-NEXT: null
-- CHECK-NEXT: wait
-- CHECK-NEXT: process c in block 0: process on unknown 10 at
-- CHECK-NEXT: case unknown 11
-- CHECK-NEXT: when 1
-- CHECK-NEXT: null
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the type integer of this expression are given by no choice (LRM 11.6, 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the subtype integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the subtype integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0343]: the expression of a case is of type pair: it must be discrete, or a one-dimensional array of elements of a character type (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0343]: the expression of a case is of type pair: it must be discrete, or a one-dimensional array of elements of a character type (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: no attribute missing is visible
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the subtype integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0467]: :top declares no object missing (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0438]: values -2147483648 to 0 of the subtype integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity list is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the selector of the case statement is an external name, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type pair is record
    x : integer;
  end record;
  signal n : integer;
  signal w : pair;
  signal q : bit;
  attribute lev : integer;
  attribute lev of n : signal is 2;
  attribute two : pair;
  attribute two of n : signal is (x => 2);
begin
  a : with n'lev select q <= '1' when 1;
  b : process
  begin
    case n'lev is
      when 1 => null;
    end case;
    case << signal .top.n : integer >> is
      when 1 => null;
    end case;
    case (<< signal .top.n : integer >>) is
      when 1 => null;
    end case;
    case n'two is
      when others => null;
    end case;
    case << signal .top.w : pair >> is
      when others => null;
    end case;
    case n'lev is
      when others => null;
    end case;
    case n'missing is
      when 1 => null;
    end case;
    case << signal .top.missing : integer >> is
      when 1 => null;
    end case;
    wait;
  end process;
  c : process (all)
  begin
    case << signal .top.n : integer >> is
      when 1 => null;
    end case;
  end process;
end architecture;
