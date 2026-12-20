-- A configuration specification only applies to instances labelled in the
-- statement part of its own declarative region, not in nested blocks
-- (LRM 7.3.1).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 39..42 top -> work.top@entity
-- CHECK-NEXT: 89..90 u -> unresolved
-- CHECK-NEXT: 93..97 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 144..148 comp -> work.top(rtl).comp@component
-- CHECK-NOT: error
-- CHECK: e.vhd:89..90: error[DT0206]: no component instantiation labelled u
-- CHECK-NOT: error
-- FILE: e.vhd
entity top is
end;
architecture rtl of top is
  component comp is
  end component;
  for u : comp use open;
begin
  blk : block
  begin
    u : comp;
  end block;
end;
