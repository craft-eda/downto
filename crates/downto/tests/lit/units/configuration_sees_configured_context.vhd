-- Binding indications see the library clauses of the configured entity.
-- RUN: downto units lib=leaf.vhd top.vhd cfg.vhd | FileCheck %s
-- CHECK: work.cfg configuration of work.top
-- CHECK-NEXT: deps lib.leaf work.top work.top(rtl)
-- CHECK-NEXT: binds lib.leaf(a)
-- FILE: leaf.vhd
entity leaf is
end;
architecture a of leaf is
begin
end;
architecture b of leaf is
begin
end;
-- FILE: top.vhd
library lib;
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
    for all : leaf
      use entity lib.leaf(a);
    end for;
  end for;
end;
