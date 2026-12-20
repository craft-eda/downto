-- Homographs made visible by two use clauses hide each other (LRM 12.4); neither is chosen.
-- RUN: not downto units l1=a.vhd l2=b.vhd top.vhd 2>&1 | FileCheck %s
-- CHECK: arch rtl
-- CHECK-NEXT: deps work.top
-- CHECK: top.vhd:105..109: error[DT0203]: leaf is made visible by more than one use clause: l1.leaf, l2.leaf
-- CHECK-NEXT: top.vhd:20..26: note: l1.leaf is made visible here
-- CHECK-NEXT: top.vhd:32..38: note: l2.leaf is made visible here
-- FILE: a.vhd
entity leaf is
end;
-- FILE: b.vhd
entity leaf is
end;
-- FILE: top.vhd
library l1, l2;
use l1.all;
use l2.all;
entity top is
end;
architecture rtl of top is
begin
  u : entity leaf;
end;
