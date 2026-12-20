-- `use open` binds nothing.
-- RUN: downto units top.vhd cfg.vhd | FileCheck %s
-- CHECK: work.cfg configuration of work.top
-- CHECK-NEXT: deps work.top work.top(rtl)
-- FILE: top.vhd
entity top is
end;
architecture rtl of top is
  component leaf is
  end component;
begin
  u : leaf;
end;
-- FILE: cfg.vhd
configuration cfg of top is
  for rtl
    for u : leaf
      use open;
    end for;
  end for;
end;
