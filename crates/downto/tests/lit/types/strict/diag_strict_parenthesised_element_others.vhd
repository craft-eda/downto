-- Under --strict, an aggregate with others enclosed in parentheses as the
-- value of an element association is DT0901, at any depth of parentheses,
-- and not DT0906 as well. A record aggregate with others as an element
-- has no index range to determine and reports nothing (LRM 9.3.3.3).
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.r : work.p.outer
-- CHECK-NEXT: t.vhd:201..216: error[DT0901]: an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:262..277: error[DT0901]: an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  type inner is record
    x : integer;
  end record;
  type outer is record
    i : inner;
  end record;
  constant q2 : mem := (0 => ((others => '0')), 1 => x"A");
  constant q4 : mem := (0 => (((others => '1'))), 1 => x"B");
  constant r : outer := (i => (others => 0));
end;
