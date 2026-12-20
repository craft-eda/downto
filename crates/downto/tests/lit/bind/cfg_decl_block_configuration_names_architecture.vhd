-- A configuration declaration names its entity, and its outermost block
-- configuration names one of that entity's architectures (LRM 3.4.1, 3.4.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 110..113 top -> work.top@entity
-- CHECK-NEXT: 123..124 b -> work.top(b)@architecture
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity top is
end;
architecture a of top is
begin
end;
architecture b of top is
begin
end;
configuration c of top is
  for b
  end for;
end;
