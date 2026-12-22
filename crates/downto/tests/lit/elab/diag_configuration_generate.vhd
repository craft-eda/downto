-- The generate specifications of block configurations (LRM 3.4.2): a
-- discrete range or an expression only for a for generate statement, each
-- value in the range of its parameter (DT0449); none for a block statement;
-- an alternative label for a case generate statement, and for an if
-- generate statement whose first condition has one (DT0454). At most one
-- block configuration applies to a block (DT0448).
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   generic n : natural = 1
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:   g(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:   h(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:   h(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:   h(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:   h(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:   c0: if generate, alternative 1
-- CHECK-NEXT:   c1: if generate, alternative first
-- CHECK-NEXT:   c2: case generate, alternative one
-- CHECK-NEXT: t.vhd:474..480: error[DT0449]: the range 1 to 5 of this generate specification does not belong to the range 0 to 3 of the parameter of generate statement g (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:505..506: error[DT0449]: the value 7 of this generate specification does not belong to the range 0 to 3 of the parameter of generate statement g (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:529..533: error[DT0448]: block g(1) has a block configuration before this one in the same block configuration (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:578..582: error[DT0448]: block h(2) has a block configuration before this one in the same block configuration (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:627..628: error[DT0448]: block statement b has a block configuration before this one in the same block configuration (LRM 3.4.2) (in instance :top:b)
-- CHECK-NEXT: t.vhd:650..654: error[DT0454]: b labels a block statement, so a block configuration of it has no generate specification (LRM 3.4.2) (in instance :top:b)
-- CHECK-NEXT: t.vhd:676..681: error[DT0454]: c0 labels an if generate statement, so the generate specification of a block configuration of it is an alternative label (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:727..729: error[DT0448]: if generate statement c0 has a block configuration without a generate specification before this one in the same block configuration (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:751..753: error[DT0454]: the first condition of if generate statement c1 has an alternative label, so a block configuration of it names an alternative label (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:806..815: error[DT0448]: alternative first of generate statement c1 has a block configuration before this one in the same block configuration (LRM 3.4.2) (in instance :top)
-- CHECK-NEXT: t.vhd:837..839: error[DT0454]: c2 labels a case generate statement, so a block configuration of it names an alternative label (LRM 3.4.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural := 1);
end entity;
architecture rtl of top is
begin
  g : for i in 0 to 3 generate
  end generate;
  h : for i in 0 to 3 generate
  end generate;
  b : block is
  begin
  end block;
  c0 : if n > 0 generate
  end generate;
  c1 : if first: n > 0 generate
  else other: generate
  end generate;
  c2 : case n generate
    when one: 1 =>
    when others =>
  end generate;
end architecture;
configuration cfg of top is
  for rtl
    for g(1 to 5)
    end for;
    for g(7)
    end for;
    for g(1)
    end for;
    for h
    end for;
    for h(2)
    end for;
    for b
    end for;
    for b
    end for;
    for b(1)
    end for;
    for c0(1)
    end for;
    for c0
    end for;
    for c0
    end for;
    for c1
    end for;
    for c1(first)
    end for;
    for c1(first)
    end for;
    for c2
    end for;
    for c2(one)
    end for;
  end for;
end configuration;
