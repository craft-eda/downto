-- Index specifications are expressions whose names resolve in the configured
-- architecture, including the entity's generics (LRM 3.4.2, 12.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 192..195 top -> work.top@entity
-- CHECK-NEXT: 205..208 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 217..218 g -> work.top(rtl).g@label
-- CHECK-NEXT: 219..223 last -> work.top(rtl).last@constant
-- CHECK-NEXT: 246..247 g -> work.top(rtl).g@label
-- CHECK-NEXT: 253..254 n -> work.top.n@generic
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity top is
  generic (n : natural := 4);
end;
architecture rtl of top is
  constant last : natural := n - 1;
begin
  g : for j in 0 to last generate
  end generate;
end;
configuration c of top is
  for rtl
    for g(last)
    end for;
    for g(0 to n - 2)
    end for;
  end for;
end;
